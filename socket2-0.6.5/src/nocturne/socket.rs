//! Nocturne の `Socket`。
//!
//! カーネルには、開く前の socket が無い：TCP は `tcp_listen`（受動の open）か `tcp_connect_start`（能動の open）で、
//! UDP は `udp_open` で、住所と port を決めて一度に開く（`common/net_abi.h` の `SYS_NET_*`）。だから `Socket::new` は
//! family と種類だけを持ち、`bind` は TCP の手元の住所を覚え、`listen`・`connect`・`accept` と UDP の `bind`・
//! `connect`・`send_to` がカーネルの socket を開く。
//!
//! カーネルの網の呼出しは一回ごとに期限を受け、socket に待ち方の値は無い。待つか待たないか
//! （`set_nonblocking`）と時間の限り（`set_read_timeout`・`set_write_timeout`）と UDP の相手（カーネルに
//! UDP の接続は無い）は、この値が持ち、呼出しの期限と送り先にする。`SockRef` が借りたハンドルでは、
//! それらは持ち主の値で、ここからは見えない。TCP の選び（keep-alive、Nagle、輪の大きさ）はカーネルの socket の
//! もの（`tcp_options`）で、開く前に置いた値は開いた時に渡す。

use std::fmt;
use std::io::{self, Read, Write};
use std::mem::MaybeUninit;
use std::net::{Ipv4Addr, Ipv6Addr, Shutdown, SocketAddr, SocketAddrV4, SocketAddrV6};
use std::os::nocturne::io::{AsRawHandle, BorrowedHandle, FromRawHandle, OwnedHandle, RawHandle};
use std::os::nocturne::net::NonblockingExt;
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::{Mutex, MutexGuard, OnceLock};
use std::time::Duration;

use crate::sys::{self, c_int, cvt, deadline, endpoint, endpoint_any, error, from_native, owned, unsupported, wait};
use crate::{Domain, Protocol, SockAddr, TcpKeepalive, Type};

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
enum Kind {
    Stream,
    Datagram,
}

const BORROWED: &str =
    "SockRef が借りた socket：待ち方、時間の限り、UDP の相手は持ち主の値で、ここからは見えず変えられない";

fn lock<T>(m: &Mutex<T>) -> MutexGuard<'_, T> {
    m.lock().unwrap_or_else(|e| e.into_inner())
}

fn not_connected() -> io::Error {
    error(libc::KABI_ERR_NOT_CONNECTED)
}

fn already_open() -> io::Error {
    io::Error::new(io::ErrorKind::InvalidInput, "socket はもう開いている")
}

fn other_family() -> io::Error {
    io::Error::new(io::ErrorKind::InvalidInput, "住所の family が socket の Domain と違う")
}

/// ハンドルの種類から socket の種類。
fn kind_of(handle: RawHandle) -> Option<Kind> {
    let k = unsafe { libc::n_handle_kind(handle) };
    if k == libc::KABI_KIND_TCP as libc::n_result {
        Some(Kind::Stream)
    } else if k == libc::KABI_KIND_UDP as libc::n_result {
        Some(Kind::Datagram)
    } else {
        None
    }
}

/// ハンドルの local と remote の端（`n_net_endpoints`）。
fn endpoints(h: RawHandle) -> io::Result<(libc::kabi_net_endpoint, libc::kabi_net_endpoint)> {
    let mut local = libc::kabi_net_endpoint::default();
    let mut remote = libc::kabi_net_endpoint::default();
    cvt(unsafe { libc::n_net_endpoints(h, &mut local, &mut remote) })?;
    Ok((local, remote))
}

/// カーネルの TCP の socket の選びの始めの値（`common/net_abi.h`）。輪の大きさの 0 は変えない印で、開く時の大きさは網の核が決める。
const OPTIONS_START: libc::kabi_net_tcp_options = libc::kabi_net_tcp_options {
    keepalive_idle: libc::KABI_TCP_KEEPALIVE_START_IDLE,
    keepalive_interval: libc::KABI_TCP_KEEPALIVE_START_INTERVAL,
    give_up: libc::KABI_TCP_GIVE_UP_START,
    keepalive_probes: libc::KABI_TCP_KEEPALIVE_START_PROBES,
    keepalive_on: 0,
    no_delay: 0,
    reserved: 0,
    send_bytes: 0,
    receive_bytes: 0,
};

/// Nocturne のカーネルの TCP か UDP の socket。開く前は family と種類と手元の住所だけを持つ。
pub struct Socket {
    /// 開いたカーネルの socket。
    open: OnceLock<OwnedHandle>,
    /// 種類。ハンドルが TCP でも UDP でもなければ無し。
    kind: Option<Kind>,
    /// `new` の family。ハンドルから作った値は開いたハンドルの端が family を言うので無し。
    domain: Option<Domain>,
    /// `bind` が決めた手元の住所。TCP では開くまでここにだけある。
    local: Mutex<Option<SocketAddr>>,
    /// `SockRef` が借りたハンドル。
    borrowed: bool,
    nonblocking: AtomicBool,
    /// `shutdown(Read)` の後：読みは終わり（0）。カーネルの TCP に読む側だけの終わりは無い。
    read_closed: AtomicBool,
    read_timeout: Mutex<Option<Duration>>,
    write_timeout: Mutex<Option<Duration>>,
    /// UDP の `connect` の相手。
    peer: Mutex<Option<SocketAddr>>,
    /// 開く前の TCP の socket に置いた選び。開いた時にカーネルの socket へ渡す。
    options: Mutex<Option<libc::kabi_net_tcp_options>>,
    /// 開く前の IPv6 の socket：全部の住所に立つ時に IPv6 だけに立つ（偽なら両方の family、`KABI_NET_ANY`）。
    only_v6: AtomicBool,
}

impl Socket {
    fn with(open: Option<OwnedHandle>, kind: Option<Kind>, domain: Option<Domain>, borrowed: bool) -> Socket {
        let cell = OnceLock::new();
        if let Some(handle) = open {
            let _ = cell.set(handle);
        }
        Socket {
            open: cell,
            kind,
            domain,
            local: Mutex::new(None),
            borrowed,
            nonblocking: AtomicBool::new(false),
            read_closed: AtomicBool::new(false),
            read_timeout: Mutex::new(None),
            write_timeout: Mutex::new(None),
            peer: Mutex::new(None),
            options: Mutex::new(None),
            only_v6: AtomicBool::new(true),
        }
    }

    /// `SockRef` のための、借りたハンドルの値。落とさずに捨てる（`ManuallyDrop`）。
    pub(crate) fn borrowed(handle: RawHandle) -> Socket {
        // SAFETY: 呼ぶ側（SockRef）はこの値を落とさないので、ハンドルを閉じない。
        let h = unsafe { OwnedHandle::from_raw_handle(handle) };
        Socket::with(Some(h), kind_of(handle), None, true)
    }

    pub(crate) fn as_raw(&self) -> Option<RawHandle> {
        self.open.get().map(|h| h.as_raw_handle())
    }

    fn kind(&self) -> io::Result<Kind> {
        self.kind.ok_or_else(|| error(libc::KABI_ERR_WRONG_KIND))
    }

    fn raw(&self) -> io::Result<RawHandle> {
        self.as_raw().ok_or_else(not_connected)
    }

    fn mine(&self) -> io::Result<()> {
        if self.borrowed {
            unsupported(BORROWED)
        } else {
            Ok(())
        }
    }

    fn read_deadline(&self) -> io::Result<u64> {
        self.mine()?;
        Ok(deadline(self.nonblocking.load(Ordering::Relaxed), *lock(&self.read_timeout)))
    }

    fn write_deadline(&self) -> io::Result<u64> {
        self.mine()?;
        Ok(deadline(self.nonblocking.load(Ordering::Relaxed), *lock(&self.write_timeout)))
    }

    /// 開く前の socket の全部の住所と空きの port。
    fn unspecified(&self) -> SocketAddr {
        if self.domain == Some(Domain::IPV6) {
            SocketAddr::V6(SocketAddrV6::new(Ipv6Addr::UNSPECIFIED, 0, 0, 0))
        } else {
            SocketAddr::V4(SocketAddrV4::new(Ipv4Addr::UNSPECIFIED, 0))
        }
    }

    /// 開く時に渡す手元の端：IPv6 だけでない IPv6 の socket の全部の住所は、両方の family の全部の住所。
    fn local_endpoint(&self, local: SocketAddr) -> libc::kabi_net_endpoint {
        match local {
            SocketAddr::V6(a) if a.ip().is_unspecified() && !self.only_v6.load(Ordering::Relaxed) => {
                endpoint_any(a.port())
            }
            _ => endpoint(local),
        }
    }

    /// 住所の family が `new` の family と合うか。
    fn same_family(&self, address: SocketAddr) -> io::Result<()> {
        match self.domain {
            Some(d) if d != Domain::for_address(address) => Err(other_family()),
            _ => Ok(()),
        }
    }

    /// カーネルの socket を `open` で開く。開く間は `local` の錠を持ち、二度は開かない。
    fn open_with(&self, open: impl FnOnce(Option<SocketAddr>) -> io::Result<OwnedHandle>) -> io::Result<()> {
        let local = lock(&self.local);
        if self.open.get().is_some() {
            return Err(already_open());
        }
        let handle = open(*local)?;
        if let Some(set) = *lock(&self.options) {
            cvt(unsafe { libc::tcp_options(handle.as_raw_handle(), &set, std::ptr::null_mut()) })?;
        }
        self.open.set(handle).map_err(|_| already_open())
    }

    /// まだ開いていない UDP の socket を、全部の住所の空きの port に開く。
    fn udp_open(&self) -> io::Result<RawHandle> {
        if let Some(h) = self.as_raw() {
            return Ok(h);
        }
        let _local = lock(&self.local);
        if let Some(h) = self.as_raw() {
            return Ok(h);
        }
        let h = owned(unsafe { libc::udp_open(&self.local_endpoint(self.unspecified())) })?;
        let raw = h.as_raw_handle();
        self.open.set(h).map_err(|_| already_open())?;
        Ok(raw)
    }

    /// 開く前の socket。`domain` は IPv4 か IPv6、`ty` と `protocol` は TCP（`Type::STREAM`）か UDP（`Type::DGRAM`）。
    pub fn new(domain: Domain, ty: Type, protocol: Option<Protocol>) -> io::Result<Socket> {
        Socket::new_raw(domain, ty, protocol)
    }

    /// `new` と同じ：Nocturne に socket を開く時の旗は無い。
    pub fn new_raw(domain: Domain, ty: Type, protocol: Option<Protocol>) -> io::Result<Socket> {
        if domain != Domain::IPV4 && domain != Domain::IPV6 {
            return unsupported("Nocturne のカーネルの網の住所は IPv4 と IPv6");
        }
        let kind = match (ty, protocol) {
            (Type::STREAM, None | Some(Protocol::TCP)) => Kind::Stream,
            (Type::DGRAM, None | Some(Protocol::UDP)) => Kind::Datagram,
            _ => return unsupported("Nocturne のカーネルの網の socket は TCP と UDP だけ"),
        };
        Ok(Socket::with(None, Some(kind), Some(domain), false))
    }

    /// 手元の住所（この系の住所の一つか全部の住所）と port（0 は空きの port）。UDP はここで開く。TCP は
    /// `listen` か `connect` で開く。
    pub fn bind(&self, address: &SockAddr) -> io::Result<()> {
        let a = address.socket();
        self.same_family(a)?;
        let mut local = lock(&self.local);
        match self.kind()? {
            Kind::Stream => {
                if self.open.get().is_some() || local.is_some() {
                    return Err(already_open());
                }
                *local = Some(a);
                Ok(())
            }
            Kind::Datagram => {
                if self.open.get().is_some() {
                    return Err(already_open());
                }
                let h = owned(unsafe { libc::udp_open(&self.local_endpoint(a)) })?;
                self.open.set(h).map_err(|_| already_open())?;
                *local = Some(a);
                Ok(())
            }
        }
    }

    /// TCP：能動の open（`tcp_connect_start`。`bind` した手元の住所と port から）。待たない socket は <SYN> を出した
    /// ところで返り、握手はその後に進む：終わる（成っても成らなくても）と送れる（`KABI_EVENT_SENDABLE`）ようになり、
    /// 結果は `take_error` が言う。待つ socket は握手の終わりまで待つ（時間の限りは `set_write_timeout`）。
    ///
    /// UDP：送り先と、受ける datagram の送り手を決める。開いていなければ空きの port に開く。
    pub fn connect(&self, address: &SockAddr) -> io::Result<()> {
        let a = address.socket();
        match self.kind()? {
            Kind::Stream => {
                let nonblocking = self.nonblocking.load(Ordering::Relaxed);
                let d = self.write_deadline()?;
                self.connect_stream(a, (!nonblocking).then_some(d))
            }
            Kind::Datagram => {
                self.mine()?;
                self.udp_open()?;
                *lock(&self.peer) = Some(a);
                Ok(())
            }
        }
    }

    /// `connect` を `timeout` まで待つ。待たない socket でも握手の終わりまで待つ。
    pub fn connect_timeout(&self, addr: &SockAddr, timeout: Duration) -> io::Result<()> {
        match self.kind()? {
            Kind::Stream => self.connect_stream(addr.socket(), Some(deadline(false, Some(timeout)))),
            Kind::Datagram => self.connect(addr),
        }
    }

    /// `to` への能動の open。`until` が有れば、その期限まで握手の終わりを待つ。
    fn connect_stream(&self, to: SocketAddr, until: Option<u64>) -> io::Result<()> {
        self.same_family(to)?;
        self.open_with(|local| {
            let remote = endpoint(to);
            let local = local.map(|l| self.local_endpoint(l));
            let h = owned(unsafe {
                libc::tcp_connect_start(&remote, local.as_ref().map_or(std::ptr::null(), |l| l))
            })?;
            if let Some(d) = until {
                connected(h.as_raw_handle(), d)?;
            }
            Ok(h)
        })
    }

    /// TCP の受動の open（`tcp_listen`）。`backlog` が 0 以下ならカーネルの既定。
    pub fn listen(&self, backlog: c_int) -> io::Result<()> {
        if self.kind()? != Kind::Stream {
            return Err(io::Error::new(io::ErrorKind::InvalidInput, "UDP の socket は接続を受けない"));
        }
        self.open_with(|local| {
            let local = self.local_endpoint(local.unwrap_or_else(|| self.unspecified()));
            owned(unsafe { libc::tcp_listen(&local, backlog) })
        })
    }

    /// 受けた次の接続（`tcp_accept`）。新しい socket は待つ。
    pub fn accept(&self) -> io::Result<(Socket, SockAddr)> {
        let h = self.raw()?;
        let d = self.read_deadline()?;
        let mut remote = libc::kabi_net_endpoint::default();
        let s = owned(unsafe { libc::tcp_accept(h, &mut remote, d) })?;
        let remote = from_native(&remote);
        let socket = Socket::with(Some(s), Some(Kind::Stream), Some(Domain::for_address(remote)), false);
        Ok((socket, SockAddr::from(remote)))
    }

    /// `accept` と同じ：Nocturne に受けた socket の旗は無い。
    pub fn accept_raw(&self) -> io::Result<(Socket, SockAddr)> {
        self.accept()
    }

    /// 手元の住所。開く前は `bind` が決めた住所で、port 0 は開く時に決まる。両方の family に立つ socket は `[::]`。
    pub fn local_addr(&self) -> io::Result<SockAddr> {
        let Some(h) = self.as_raw() else {
            return Ok(SockAddr::from(lock(&self.local).unwrap_or_else(|| self.unspecified())));
        };
        Ok(SockAddr::from(from_native(&endpoints(h)?.0)))
    }

    /// 相手の住所。listener と、相手を決めていない UDP には無い。
    pub fn peer_addr(&self) -> io::Result<SockAddr> {
        match self.kind()? {
            Kind::Stream => {
                let (_, remote) = endpoints(self.raw()?)?;
                if remote.ip.family as libc::kabi_net_family == libc::KABI_NET_ANY {
                    return Err(not_connected());
                }
                Ok(SockAddr::from(from_native(&remote)))
            }
            Kind::Datagram => {
                self.mine()?;
                lock(&self.peer).map(SockAddr::from).ok_or_else(not_connected)
            }
        }
    }

    /// socket の種類。
    pub fn r#type(&self) -> io::Result<Type> {
        Ok(match self.kind()? {
            Kind::Stream => Type::STREAM,
            Kind::Datagram => Type::DGRAM,
        })
    }

    /// 開いたカーネルの socket の二つ目のハンドル（`n_handle_duplicate`）。待ち方、時間の限り、UDP の相手は
    /// この値の今のものを写し、その後はそれぞれの値が持つ。
    pub fn try_clone(&self) -> io::Result<Socket> {
        self.mine()?;
        let h = owned(unsafe { libc::n_handle_duplicate(self.raw()?) })?;
        let clone = Socket::with(Some(h), self.kind, self.domain, false);
        clone.nonblocking.store(self.nonblocking.load(Ordering::Relaxed), Ordering::Relaxed);
        *lock(&clone.read_timeout) = *lock(&self.read_timeout);
        *lock(&clone.write_timeout) = *lock(&self.write_timeout);
        *lock(&clone.peer) = *lock(&self.peer);
        Ok(clone)
    }

    /// 待たないか。
    pub fn nonblocking(&self) -> io::Result<bool> {
        self.mine()?;
        Ok(self.nonblocking.load(Ordering::Relaxed))
    }

    /// 待たないなら、待つ呼出しは過ぎた期限で呼び、待つものがあれば `WouldBlock` を返す。
    pub fn set_nonblocking(&self, nonblocking: bool) -> io::Result<()> {
        self.mine()?;
        self.nonblocking.store(nonblocking, Ordering::Relaxed);
        Ok(())
    }

    /// 書く側の終わりは FIN（`tcp_finish`、RFC 9293 の CLOSE）。読む側の終わりはこちらで読みを止める。
    pub fn shutdown(&self, how: Shutdown) -> io::Result<()> {
        if self.kind()? == Kind::Datagram {
            return unsupported("Nocturne の UDP は接続を持たず、終わりも無い");
        }
        let h = self.raw()?;
        let read = matches!(how, Shutdown::Read | Shutdown::Both);
        if read {
            self.mine()?;
        }
        if matches!(how, Shutdown::Write | Shutdown::Both) {
            cvt(unsafe { libc::tcp_finish(h) })?;
        }
        if read {
            self.read_closed.store(true, Ordering::Relaxed);
        }
        Ok(())
    }

    /// TCP の受けたバイトか、UDP の次の datagram（入らない分は捨てる）。
    pub fn recv(&self, buf: &mut [MaybeUninit<u8>]) -> io::Result<usize> {
        match self.kind()? {
            Kind::Stream => self.recv_stream(buf),
            Kind::Datagram => self.recv_from(buf).map(|(n, _)| n),
        }
    }

    fn recv_stream(&self, buf: &mut [MaybeUninit<u8>]) -> io::Result<usize> {
        let h = self.raw()?;
        let d = self.read_deadline()?;
        if buf.is_empty() || self.read_closed.load(Ordering::Relaxed) {
            return Ok(0);
        }
        cvt(unsafe { libc::tcp_recv(h, buf.as_mut_ptr().cast(), buf.len(), d) }).map(|n| n as usize)
    }

    /// 受けたものと送り手。UDP で相手を決めていれば、ほかからの datagram は捨てて次を見る。
    pub fn recv_from(&self, buf: &mut [MaybeUninit<u8>]) -> io::Result<(usize, SockAddr)> {
        if self.kind()? == Kind::Stream {
            let n = self.recv_stream(buf)?;
            return Ok((n, self.peer_addr()?));
        }
        let h = self.raw()?;
        // 期限は時刻なので、捨てた datagram の後も同じ期限で待つ。
        let d = self.read_deadline()?;
        let peer = *lock(&self.peer);
        loop {
            let mut info = libc::kabi_net_received::default();
            let r = unsafe { libc::udp_receive(h, buf.as_mut_ptr().cast(), buf.len(), &mut info, d, sys::NO_CANCEL) };
            let n = (cvt(r)? as usize).min(buf.len());
            let from = from_native(&info.from);
            if peer.is_none_or(|p| p == from) {
                return Ok((n, SockAddr::from(from)));
            }
        }
    }

    /// カーネルの網は受けたものを残したまま見せる口を持たない。
    pub fn peek(&self, _buf: &mut [MaybeUninit<u8>]) -> io::Result<usize> {
        no_peek()
    }

    /// カーネルの網は受けたものを残したまま見せる口を持たない。
    pub fn peek_from(&self, _buf: &mut [MaybeUninit<u8>]) -> io::Result<(usize, SockAddr)> {
        no_peek()
    }

    /// カーネルの網は受けたものを残したまま見せる口を持たない。
    pub fn peek_sender(&self) -> io::Result<SockAddr> {
        no_peek()
    }

    /// TCP は送りの輪に入った前の部分の長さ、UDP は相手への一つの datagram。
    pub fn send(&self, buf: &[u8]) -> io::Result<usize> {
        match self.kind()? {
            Kind::Stream => {
                let h = self.raw()?;
                let d = self.write_deadline()?;
                if buf.is_empty() {
                    return Ok(0);
                }
                let r = unsafe {
                    if self.nonblocking.load(Ordering::Relaxed) {
                        libc::tcp_send_some(h, buf.as_ptr().cast(), buf.len())
                    } else {
                        libc::tcp_send_until(h, buf.as_ptr().cast(), buf.len(), d)
                    }
                };
                cvt(r).map(|n| n as usize)
            }
            Kind::Datagram => {
                let h = self.raw()?;
                let d = self.write_deadline()?;
                let peer = lock(&self.peer).ok_or_else(not_connected)?;
                send_datagram(h, peer, buf, d)
            }
        }
    }

    /// UDP の datagram を `addr` へ。開いていなければ空きの port に開く。
    pub fn send_to(&self, buf: &[u8], addr: &SockAddr) -> io::Result<usize> {
        if self.kind()? == Kind::Stream {
            return Err(io::Error::new(io::ErrorKind::InvalidInput, "TCP の送りは接続の相手へ行き、送り先を受けない"));
        }
        let d = self.write_deadline()?;
        let h = self.udp_open()?;
        send_datagram(h, addr.socket(), buf, d)
    }
}

/// 能動の open の握手の終わりを期限まで待つ（`tcp_result`）。期限が来るか待ちが失敗すれば、接続は RST で終える
/// （`tcp_cancel`）。
fn connected(h: RawHandle, until: u64) -> io::Result<()> {
    loop {
        let r = unsafe { libc::tcp_result(h) };
        if r != -(libc::KABI_ERR_NOT_READY as libc::n_result) {
            return cvt(r).map(drop);
        }
        if let Err(e) = wait(h, libc::KABI_EVENT_SENDABLE, until) {
            unsafe { libc::tcp_cancel(h) };
            return Err(e);
        }
    }
}

fn no_peek<T>() -> io::Result<T> {
    unsupported("Nocturne の網は受けたものを残して読む口を持たない（SYS_NET_TCP_RECEIVE・SYS_NET_UDP_RECEIVE は取り出す）")
}

/// 一つの datagram（`udp_send_to`）。送りの輪が一杯なら期限まで空きを待つ（待たない socket は過ぎた期限 0 で
/// `WouldBlock`）。宛先の近隣を尋ねる間の datagram はカーネルが持ち、呼出しは待たない。
fn send_datagram(h: RawHandle, to: SocketAddr, buf: &[u8], until: u64) -> io::Result<usize> {
    let to = endpoint(to);
    loop {
        let r = unsafe { libc::udp_send_to(h, &to, buf.as_ptr().cast(), buf.len()) };
        if r != -(libc::KABI_ERR_NOT_READY as libc::n_result) || until == 0 {
            return cvt(r).map(|n| n as usize);
        }
        wait(h, libc::KABI_EVENT_SENDABLE, until)?;
    }
}

/// socket の設定。カーネルが決めた値は、その値の時だけ受ける。
impl Socket {
    /// 255.255.255.255 への送りは、adapter に立つ socket（サービス network の DHCPv4）だけに許される。
    pub fn broadcast(&self) -> io::Result<bool> {
        Ok(false)
    }

    /// 断る値（偽）だけを受ける。
    pub fn set_broadcast(&self, broadcast: bool) -> io::Result<()> {
        if broadcast {
            unsupported("Nocturne の網の 255.255.255.255 への送りは adapter に立つ socket（KABI_CAP_NETWORK）だけ")
        } else {
            Ok(())
        }
    }

    /// TCP の接続が終わった理由（`tcp_result`）。握手の途中と、立っている間と、順に閉じた接続は無し。
    /// UDP の誤りは呼出しの結果で返り、溜めておく誤りは無い。
    pub fn take_error(&self) -> io::Result<Option<io::Error>> {
        if self.kind()? == Kind::Datagram {
            return Ok(None);
        }
        let Some(h) = self.as_raw() else {
            return Ok(None);
        };
        let r = unsafe { libc::tcp_result(h) };
        if r >= 0 || r == -(libc::KABI_ERR_NOT_READY as libc::n_result) {
            return Ok(None);
        }
        Ok(cvt(r).err())
    }

    /// keep-alive（RFC 9293 の 3.8.4）。listener では、受ける接続の始めの値。
    pub fn keepalive(&self) -> io::Result<bool> {
        Ok(self.options()?.keepalive_on != 0)
    }

    /// keep-alive を入れるか切る。間隔と回数は今の値のまま。
    pub fn set_keepalive(&self, keepalive: bool) -> io::Result<()> {
        self.change_options(|o| o.keepalive_on = keepalive as u32)
    }

    /// ハンドルを閉じると、送りの輪の残りと FIN を送り、待ちは呼ぶ側に返る（`KABI_KIND_TCP`）。
    pub fn linger(&self) -> io::Result<Option<Duration>> {
        Ok(None)
    }

    /// 閉じる時に待つ設定と、閉じる時に接続を断つ設定は無い。
    pub fn set_linger(&self, linger: Option<Duration>) -> io::Result<()> {
        match linger {
            None => Ok(()),
            Some(_) => unsupported("Nocturne の TCP は閉じる時の linger の設定を持たない（閉じると送りの輪を送って FIN）"),
        }
    }

    /// TCP の受けの輪の大きさ（`tcp_options` の receive_bytes）。
    pub fn recv_buffer_size(&self) -> io::Result<usize> {
        self.buffer_size(|o| o.receive_bytes)
    }

    /// 窓の scale を決めた後（握手の後）は小さくならない（`common/net_abi.h`）。
    pub fn set_recv_buffer_size(&self, size: usize) -> io::Result<()> {
        let size = buffer_bytes(size)?;
        self.change_options(|o| o.receive_bytes = size)
    }

    /// TCP の送りの輪の大きさ（`tcp_options` の send_bytes）。
    pub fn send_buffer_size(&self) -> io::Result<usize> {
        self.buffer_size(|o| o.send_bytes)
    }

    /// 送りの輪の大きさを置く。
    pub fn set_send_buffer_size(&self, size: usize) -> io::Result<()> {
        let size = buffer_bytes(size)?;
        self.change_options(|o| o.send_bytes = size)
    }

    /// 受ける呼出しの時間の限り。
    pub fn read_timeout(&self) -> io::Result<Option<Duration>> {
        self.mine()?;
        Ok(*lock(&self.read_timeout))
    }

    /// 受ける呼出しの時間の限り。`None` と 0 は限り無し。
    pub fn set_read_timeout(&self, duration: Option<Duration>) -> io::Result<()> {
        self.mine()?;
        *lock(&self.read_timeout) = duration.filter(|d| !d.is_zero());
        Ok(())
    }

    /// 送る呼出しと待つ `connect` の時間の限り。
    pub fn write_timeout(&self) -> io::Result<Option<Duration>> {
        self.mine()?;
        Ok(*lock(&self.write_timeout))
    }

    /// 送る呼出しと待つ `connect` の時間の限り。`None` と 0 は限り無し。
    pub fn set_write_timeout(&self, duration: Option<Duration>) -> io::Result<()> {
        self.mine()?;
        *lock(&self.write_timeout) = duration.filter(|d| !d.is_zero());
        Ok(())
    }

    /// TCP の listener の port はほかの listener とだけ衝突し、残った接続とは衝突しない
    /// （`kernel/src/net/tcp/mod.rs` の `listen`）。UDP の port は一つの socket だけが持つ（`udp.rs` の `free`）。
    pub fn reuse_address(&self) -> io::Result<bool> {
        Ok(self.kind()? == Kind::Stream)
    }

    /// カーネルの決めた振る舞いと同じ値だけを受ける。
    pub fn set_reuse_address(&self, reuse: bool) -> io::Result<()> {
        if reuse == self.reuse_address()? {
            Ok(())
        } else {
            unsupported("Nocturne の網の port の共有の規則は決まっている（TCP の listener どうしだけが衝突し、UDP は共有しない）")
        }
    }
}

fn no_options<T>() -> io::Result<T> {
    unsupported("この選びは TCP の接続と listener のもの（UDP の輪の大きさはカーネルの決まった値）")
}

fn nanos(d: Duration) -> u64 {
    u64::try_from(d.as_nanos()).unwrap_or(u64::MAX)
}

/// 輪の大きさ：1 から u32 の最大まで（0 は選びの記録で「変えない」の印）。
fn buffer_bytes(size: usize) -> io::Result<u64> {
    match u32::try_from(size) {
        Ok(n) if n > 0 => Ok(n.into()),
        _ => Err(io::Error::new(io::ErrorKind::InvalidInput, "輪の大きさは 1 から 4 GiB 未満まで")),
    }
}

/// IPv4 の設定。
impl Socket {
    /// カーネルは IPv4 の群を持たない（`SYS_NET_UDP_JOIN` は IPv6 の群だけ）。
    pub fn join_multicast_v4(&self, _multiaddr: &Ipv4Addr, _interface: &Ipv4Addr) -> io::Result<()> {
        no_multicast_v4()
    }

    /// カーネルは IPv4 の群を持たない。
    pub fn leave_multicast_v4(&self, _multiaddr: &Ipv4Addr, _interface: &Ipv4Addr) -> io::Result<()> {
        no_multicast_v4()
    }

    /// カーネルは IPv4 の群を持たない。
    pub fn multicast_if_v4(&self) -> io::Result<Ipv4Addr> {
        no_multicast_v4()
    }

    /// カーネルは IPv4 の群を持たない。
    pub fn set_multicast_if_v4(&self, _interface: &Ipv4Addr) -> io::Result<()> {
        no_multicast_v4()
    }

    /// カーネルは IPv4 の群を持たない。
    pub fn multicast_loop_v4(&self) -> io::Result<bool> {
        no_multicast_v4()
    }

    /// カーネルは IPv4 の群を持たない。
    pub fn set_multicast_loop_v4(&self, _loop_v4: bool) -> io::Result<()> {
        no_multicast_v4()
    }

    /// カーネルは IPv4 の群を持たない。
    pub fn multicast_ttl_v4(&self) -> io::Result<u32> {
        no_multicast_v4()
    }

    /// カーネルは IPv4 の群を持たない。
    pub fn set_multicast_ttl_v4(&self, _ttl: u32) -> io::Result<()> {
        no_multicast_v4()
    }

    /// カーネルが全部の IPv4 の datagram に書く TTL。
    pub fn ttl_v4(&self) -> io::Result<u32> {
        Ok(sys::TTL)
    }

    /// カーネルの決めた TTL と同じ値だけを受ける。
    pub fn set_ttl_v4(&self, ttl: u32) -> io::Result<()> {
        if ttl == sys::TTL {
            Ok(())
        } else {
            unsupported("Nocturne の IPv4 は全部の datagram を TTL 64 で送る（決まった値）")
        }
    }

    /// カーネルが全部の IPv4 の datagram に書く TOS。
    pub fn tos_v4(&self) -> io::Result<u32> {
        Ok(sys::TOS)
    }

    /// カーネルの決めた TOS と同じ値だけを受ける。
    pub fn set_tos_v4(&self, tos: u32) -> io::Result<()> {
        if tos == sys::TOS {
            Ok(())
        } else {
            unsupported("Nocturne の IPv4 は全部の datagram を TOS 0 で送る（決まった値）")
        }
    }
}

fn no_multicast_v4<T>() -> io::Result<T> {
    unsupported("Nocturne の網は IPv4 の multicast の群を持たない")
}

fn no_v6_option<T>() -> io::Result<T> {
    unsupported("Nocturne の IPv6 の hop limit と multicast の送りは socket ごとの選びを持たない")
}

/// IPv6 の設定。
impl Socket {
    /// IPv6 の群に入る（MLDv2、RFC 3810。`udp_join`）。`interface` は adapter の id で、0 はカーネルが選ぶ。
    pub fn join_multicast_v6(&self, multiaddr: &Ipv6Addr, interface: u32) -> io::Result<()> {
        self.multicast_v6(multiaddr, interface, true)
    }

    /// IPv6 の群から出る（`udp_join`）。
    pub fn leave_multicast_v6(&self, multiaddr: &Ipv6Addr, interface: u32) -> io::Result<()> {
        self.multicast_v6(multiaddr, interface, false)
    }

    fn multicast_v6(&self, group: &Ipv6Addr, interface: u32, enter: bool) -> io::Result<()> {
        if self.kind()? != Kind::Datagram {
            return Err(io::Error::new(io::ErrorKind::InvalidInput, "multicast の群に入るのは UDP の socket"));
        }
        let h = self.udp_open()?;
        let group = endpoint(SocketAddr::V6(SocketAddrV6::new(*group, 0, 0, 0))).ip;
        cvt(unsafe { libc::udp_join(h, &group, interface, enter) }).map(drop)
    }

    /// multicast の hop limit は socket ごとの選びに無い。
    pub fn multicast_hops_v6(&self) -> io::Result<u32> {
        no_v6_option()
    }

    /// multicast の hop limit は socket ごとの選びに無い。
    pub fn set_multicast_hops_v6(&self, _hops: u32) -> io::Result<()> {
        no_v6_option()
    }

    /// multicast の送りの adapter は socket ごとの選びに無い。
    pub fn multicast_if_v6(&self) -> io::Result<u32> {
        no_v6_option()
    }

    /// multicast の送りの adapter は socket ごとの選びに無い。
    pub fn set_multicast_if_v6(&self, _interface: u32) -> io::Result<()> {
        no_v6_option()
    }

    /// multicast の折り返しは socket ごとの選びに無い。
    pub fn multicast_loop_v6(&self) -> io::Result<bool> {
        no_v6_option()
    }

    /// multicast の折り返しは socket ごとの選びに無い。
    pub fn set_multicast_loop_v6(&self, _loop_v6: bool) -> io::Result<()> {
        no_v6_option()
    }

    /// IPv6 の hop limit は link の RA の CurHopLimit に従い、socket ごとの選びに無い。
    pub fn unicast_hops_v6(&self) -> io::Result<u32> {
        no_v6_option()
    }

    /// IPv6 の hop limit は link の RA の CurHopLimit に従い、socket ごとの選びに無い。
    pub fn set_unicast_hops_v6(&self, _hops: u32) -> io::Result<()> {
        no_v6_option()
    }

    /// IPv6 だけに立つか。開いた socket は手元の端の family が言う（`KABI_NET_ANY` は両方）。
    pub fn only_v6(&self) -> io::Result<bool> {
        match self.as_raw() {
            Some(h) => match endpoints(h)?.0.ip.family as libc::kabi_net_family {
                libc::KABI_NET_IPV6 => Ok(true),
                libc::KABI_NET_ANY => Ok(false),
                _ => no_only_v6(),
            },
            None if self.domain == Some(Domain::IPV6) => Ok(self.only_v6.load(Ordering::Relaxed)),
            None => no_only_v6(),
        }
    }

    /// 開く前の IPv6 の socket だけが決められる：偽なら、全部の住所に立つ時に両方の family に立つ。
    pub fn set_only_v6(&self, only_v6: bool) -> io::Result<()> {
        if self.as_raw().is_some() {
            return if self.only_v6()? == only_v6 {
                Ok(())
            } else {
                unsupported("開いた socket の family は変えられない")
            };
        }
        if self.domain != Some(Domain::IPV6) {
            return no_only_v6();
        }
        self.only_v6.store(only_v6, Ordering::Relaxed);
        Ok(())
    }
}

fn no_only_v6<T>() -> io::Result<T> {
    unsupported("IPv6 だけに立つかは IPv6 の socket の選び")
}

/// TCP の設定。
impl Socket {
    /// TCP の socket の選び：開いた socket はカーネルの値、開く前は置いた値か始めの値。
    fn options(&self) -> io::Result<libc::kabi_net_tcp_options> {
        if self.kind()? != Kind::Stream {
            return no_options();
        }
        let pending = lock(&self.options);
        let Some(h) = self.as_raw() else {
            return Ok(pending.unwrap_or(OPTIONS_START));
        };
        let mut was = libc::kabi_net_tcp_options::default();
        cvt(unsafe { libc::tcp_options(h, std::ptr::null(), &mut was) })?;
        Ok(was)
    }

    /// 選びの一つを変える。開いた socket には、輪の大きさを 0（変えない）にした記録に `change` を当てて渡す。開く前の
    /// socket では、`open_with` が開くまで `local` の錠の下で値を置くので、開く間に失われない。
    fn change_options(&self, change: impl FnOnce(&mut libc::kabi_net_tcp_options)) -> io::Result<()> {
        if self.kind()? != Kind::Stream {
            return no_options();
        }
        let _local = lock(&self.local);
        match self.as_raw() {
            Some(h) => {
                let mut set = self.options()?;
                set.send_bytes = 0;
                set.receive_bytes = 0;
                change(&mut set);
                cvt(unsafe { libc::tcp_options(h, &set, std::ptr::null_mut()) }).map(drop)
            }
            None => {
                let mut pending = lock(&self.options);
                let mut set = pending.unwrap_or(OPTIONS_START);
                change(&mut set);
                *pending = Some(set);
                Ok(())
            }
        }
    }

    /// 輪の大きさ。開く前で値を置いていなければ、大きさはカーネルが開く時に網の核の大きさで決めるので、まだ無い。
    fn buffer_size(&self, of: impl FnOnce(&libc::kabi_net_tcp_options) -> u64) -> io::Result<usize> {
        match of(&self.options()?) {
            0 => Err(not_connected()),
            n => Ok(n as usize),
        }
    }

    /// 何も送らず受けず、keep-alive の探りを始めるまでの時間。
    pub fn tcp_keepalive_time(&self) -> io::Result<Duration> {
        Ok(Duration::from_nanos(self.options()?.keepalive_idle))
    }

    /// keep-alive の探りの間隔。
    pub fn tcp_keepalive_interval(&self) -> io::Result<Duration> {
        Ok(Duration::from_nanos(self.options()?.keepalive_interval))
    }

    /// 答えの無い探りの数の上限。超えると接続は KABI_ERR_TIMEOUT で終わる。
    pub fn tcp_keepalive_retries(&self) -> io::Result<u32> {
        Ok(self.options()?.keepalive_probes)
    }

    /// keep-alive を入れ、与えられた値を置く。
    pub fn set_tcp_keepalive(&self, params: &TcpKeepalive) -> io::Result<()> {
        self.change_options(|o| {
            o.keepalive_on = 1;
            if let Some(t) = params.time {
                o.keepalive_idle = nanos(t);
            }
            if let Some(t) = params.interval {
                o.keepalive_interval = nanos(t);
            }
            if let Some(n) = params.retries {
                o.keepalive_probes = n;
            }
        })
    }

    /// Nagle（RFC 9293 の 3.7.4）を使わないか。
    pub fn tcp_nodelay(&self) -> io::Result<bool> {
        Ok(self.options()?.no_delay != 0)
    }

    /// Nagle を使わないかを置く。
    pub fn set_tcp_nodelay(&self, nodelay: bool) -> io::Result<()> {
        self.change_options(|o| o.no_delay = nodelay as u32)
    }
}

/// ハンドル。
impl Socket {
    /// 開いたカーネルの socket のハンドル。開く前は無い（`NotConnected`）。
    pub fn handle(&self) -> io::Result<BorrowedHandle<'_>> {
        let h = self.raw()?;
        // SAFETY: ハンドルは self が持ち、self の間は開いている。
        Ok(unsafe { BorrowedHandle::borrow_raw(h) })
    }

    /// 開いたカーネルの socket のハンドルを渡す。開く前は無い（`NotConnected`）。
    pub fn into_handle(self) -> io::Result<OwnedHandle> {
        // SockRef の借りた値は ManuallyDrop の中にだけあり、ここへは来ない。
        self.open.into_inner().ok_or_else(not_connected)
    }
}

impl FromRawHandle for Socket {
    /// `handle` は TCP（`KABI_KIND_TCP`）か UDP（`KABI_KIND_UDP`）のハンドル。
    unsafe fn from_raw_handle(handle: RawHandle) -> Socket {
        Socket::from(unsafe { OwnedHandle::from_raw_handle(handle) })
    }
}

impl From<OwnedHandle> for Socket {
    /// `handle` は TCP（`KABI_KIND_TCP`）か UDP（`KABI_KIND_UDP`）のハンドル。
    fn from(handle: OwnedHandle) -> Socket {
        let kind = kind_of(handle.as_raw_handle());
        Socket::with(Some(handle), kind, None, false)
    }
}

/// std の網の型との行き来：ハンドルと、値が持つもの（待ち方、時間の限り、UDP の相手）を渡す。TCP の選びは
/// カーネルの socket のもので、ハンドルと一緒に渡る。
impl Socket {
    fn open_handle(self, to: &str) -> OwnedHandle {
        match self.into_handle() {
            Ok(handle) => handle,
            Err(_) => panic!("a socket that is not open has no kernel socket to become {to}"),
        }
    }

    fn set_from_std(&self, nonblocking: bool, read: Option<Duration>, write: Option<Duration>) {
        self.nonblocking.store(nonblocking, Ordering::Relaxed);
        *lock(&self.read_timeout) = read;
        *lock(&self.write_timeout) = write;
    }

    fn timeouts(&self) -> (bool, Option<Duration>, Option<Duration>) {
        (self.nonblocking.load(Ordering::Relaxed), *lock(&self.read_timeout), *lock(&self.write_timeout))
    }
}

/// std の値を渡す時の値は std の値として正しいので、std の設定の呼出しは失敗しない。
const STD_SET: &str = "std の Nocturne の網の値の設定は値に置くだけで失敗しない";

impl From<std::net::TcpStream> for Socket {
    fn from(stream: std::net::TcpStream) -> Socket {
        let state = (stream.nonblocking(), stream.read_timeout().expect(STD_SET), stream.write_timeout().expect(STD_SET));
        let socket = Socket::from(OwnedHandle::from(stream));
        socket.set_from_std(state.0, state.1, state.2);
        socket
    }
}

impl From<std::net::TcpListener> for Socket {
    fn from(listener: std::net::TcpListener) -> Socket {
        let nonblocking = listener.nonblocking();
        let socket = Socket::from(OwnedHandle::from(listener));
        socket.set_from_std(nonblocking, None, None);
        socket
    }
}

impl From<std::net::UdpSocket> for Socket {
    fn from(udp: std::net::UdpSocket) -> Socket {
        let state = (udp.nonblocking(), udp.read_timeout().expect(STD_SET), udp.write_timeout().expect(STD_SET));
        let peer = udp.peer_addr().ok();
        let socket = Socket::from(OwnedHandle::from(udp));
        socket.set_from_std(state.0, state.1, state.2);
        *lock(&socket.peer) = peer;
        socket
    }
}

/// 開いた socket だけ：開く前の socket はカーネルの socket を持たないので、std の型にならない。
impl From<Socket> for std::net::TcpStream {
    fn from(socket: Socket) -> std::net::TcpStream {
        let (nonblocking, read, write) = socket.timeouts();
        let stream = std::net::TcpStream::from(socket.open_handle("TcpStream"));
        stream.set_nonblocking(nonblocking).expect(STD_SET);
        stream.set_read_timeout(read).expect(STD_SET);
        stream.set_write_timeout(write).expect(STD_SET);
        stream
    }
}

impl From<Socket> for std::net::TcpListener {
    fn from(socket: Socket) -> std::net::TcpListener {
        let (nonblocking, _, _) = socket.timeouts();
        let listener = std::net::TcpListener::from(socket.open_handle("TcpListener"));
        listener.set_nonblocking(nonblocking).expect(STD_SET);
        listener
    }
}

impl From<Socket> for std::net::UdpSocket {
    fn from(socket: Socket) -> std::net::UdpSocket {
        let (nonblocking, read, write) = socket.timeouts();
        let peer = *lock(&socket.peer);
        let udp = std::net::UdpSocket::from(socket.open_handle("UdpSocket"));
        udp.set_nonblocking(nonblocking).expect(STD_SET);
        udp.set_read_timeout(read).expect(STD_SET);
        udp.set_write_timeout(write).expect(STD_SET);
        if let Some(peer) = peer {
            udp.connect(peer).expect(STD_SET);
        }
        udp
    }
}

impl Read for Socket {
    fn read(&mut self, buf: &mut [u8]) -> io::Result<usize> {
        (&*self).read(buf)
    }
}

impl<'a> Read for &'a Socket {
    fn read(&mut self, buf: &mut [u8]) -> io::Result<usize> {
        // SAFETY: 初めの済んだバイトの並びは MaybeUninit<u8> の並びとして書ける。
        let buf = unsafe { &mut *(buf as *mut [u8] as *mut [MaybeUninit<u8>]) };
        self.recv(buf)
    }
}

impl Write for Socket {
    fn write(&mut self, buf: &[u8]) -> io::Result<usize> {
        self.send(buf)
    }

    fn flush(&mut self) -> io::Result<()> {
        (&*self).flush()
    }
}

impl<'a> Write for &'a Socket {
    fn write(&mut self, buf: &[u8]) -> io::Result<usize> {
        self.send(buf)
    }

    /// 送りは呼出しの中でカーネルの輪に入る：溜めはこちらに無い。
    fn flush(&mut self) -> io::Result<()> {
        Ok(())
    }
}

impl fmt::Debug for Socket {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.debug_struct("Socket")
            .field("handle", &self.as_raw())
            .field("kind", &self.kind)
            .field("local_addr", &self.local_addr().ok().and_then(|a| a.as_socket()))
            .field("peer_addr", &self.peer_addr().ok().and_then(|a| a.as_socket()))
            .finish()
    }
}
