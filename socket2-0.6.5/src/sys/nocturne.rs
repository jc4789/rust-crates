//! Nocturne のカーネルの網（中核の契約の `n_tcp_*`・`n_udp_*`・`n_net_*`）の部品。
//!
//! カーネルの socket はハンドル（種類 tcp、udp）で、開く呼出しが一つずつある：能動の open（`n_tcp_connect`）、
//! 受動の open（`n_tcp_listen`）、受けた接続（`n_tcp_accept`）、UDP（`n_udp_open`）。住所は IPv4 と IPv6 を同じ型で
//! 持つ（`struct n_net_endpoint`）。`Type`・`Protocol` の値はカーネルに渡らず、この crate の中の区別に使う。`Domain` の
//! 値は住所の family（`n_net_family` の ipv4、ipv6）と同じ数。

use std::io;
use std::mem::MaybeUninit;
use std::net::{Ipv4Addr, Ipv6Addr, SocketAddr, SocketAddrV4, SocketAddrV6};
use std::os::nocturne::io::{FromRawHandle, OwnedHandle, RawHandle};
use std::time::Duration;

pub(crate) use libc::c_int;

pub(crate) use self::tag::*;

mod tag {
    use super::c_int;

    /// 住所の family（`n_net_family`）。
    pub(crate) const DOMAIN_IPV4: c_int = libc::n_net_family::IPV4.0 as c_int;
    pub(crate) const DOMAIN_IPV6: c_int = libc::n_net_family::IPV6.0 as c_int;
    pub(crate) const TYPE_STREAM: c_int = 1;
    pub(crate) const TYPE_DGRAM: c_int = 2;
    /// IANA の Protocol Numbers の表の番号。
    pub(crate) const PROTOCOL_TCP: c_int = 6;
    pub(crate) const PROTOCOL_UDP: c_int = 17;
}

impl_debug!(crate::Domain, tag::DOMAIN_IPV4, tag::DOMAIN_IPV6);
impl_debug!(crate::Type, tag::TYPE_STREAM, tag::TYPE_DGRAM);
impl_debug!(crate::Protocol, tag::PROTOCOL_TCP, tag::PROTOCOL_UDP);

/// 受ける場所の一つ。Nocturne の網の呼出しは一つの場所だけを受ける。
pub(crate) struct MaybeUninitSlice<'a>(&'a mut [MaybeUninit<u8>]);

impl<'a> MaybeUninitSlice<'a> {
    pub(crate) fn new(buf: &'a mut [MaybeUninit<u8>]) -> MaybeUninitSlice<'a> {
        MaybeUninitSlice(buf)
    }

    pub(crate) fn as_slice(&self) -> &[MaybeUninit<u8>] {
        self.0
    }

    pub(crate) fn as_mut_slice(&mut self) -> &mut [MaybeUninit<u8>] {
        self.0
    }
}

/// カーネルが IPv4 の datagram に書く TTL と TOS（`kernel/src/net/ip.rs` の `DEFAULT_HOP` と `ipv4.rs` の頭）。
pub(crate) const TTL: u32 = 64;
pub(crate) const TOS: u32 = 0;

/// 取り消しのハンドルを渡さない待ち。
const NO_CANCEL: *const libc::n_handle = std::ptr::null();

pub(crate) fn cvt(r: libc::n_result) -> io::Result<u64> {
    if r < 0 {
        Err(io::Error::from_raw_os_error((-r).clamp(1, i32::MAX as i64) as i32))
    } else {
        Ok(r as u64)
    }
}

/// 結果コード `code`（`N_ERR_*`）の誤り。
pub(crate) fn error(code: u32) -> io::Error {
    io::Error::from_raw_os_error(code as i32)
}

/// 網の呼出しが開いた新しいハンドル（呼出しの結果が成功なら `handle` に書いてある）。
pub(crate) fn owned(r: libc::n_result, handle: i32) -> io::Result<OwnedHandle> {
    cvt(r)?;
    // SAFETY: 呼出しが開いたハンドルで、ほかに持ち主は無い。
    Ok(unsafe { OwnedHandle::from_raw_handle(handle) })
}

pub(crate) fn unsupported<T>(why: &'static str) -> io::Result<T> {
    Err(io::Error::new(io::ErrorKind::Unsupported, why))
}

pub(crate) fn tcp(h: RawHandle) -> libc::n_tcp {
    libc::n_tcp { handle: h }
}

pub(crate) fn udp(h: RawHandle) -> libc::n_udp {
    libc::n_udp { handle: h }
}

/// std の住所からカーネルの端へ。IPv6 の `scope_id` は zone（adapter の id）。`flowinfo` は端に欄が無く、渡らない。
pub(crate) fn endpoint(addr: SocketAddr) -> libc::n_net_endpoint {
    let mut out = libc::n_net_endpoint::default();
    match addr {
        SocketAddr::V4(a) => {
            out.ip.family = libc::n_net_family::IPV4;
            out.ip.bytes[..4].copy_from_slice(&a.ip().octets());
        }
        SocketAddr::V6(a) => {
            out.ip.family = libc::n_net_family::IPV6;
            out.ip.bytes = a.ip().octets();
            out.ip.zone = a.scope_id();
        }
    }
    out.port = addr.port();
    out
}

/// 両方の family の全部の住所の `port`（family の any）。
pub(crate) fn endpoint_any(port: u16) -> libc::n_net_endpoint {
    let mut out = libc::n_net_endpoint::default();
    out.ip.family = libc::n_net_family::ANY;
    out.port = port;
    out
}

/// カーネルの端から std の住所へ。住所の無い端（family の any：両方の family の全部の住所）は `[::]`。
pub(crate) fn from_native(e: &libc::n_net_endpoint) -> SocketAddr {
    if e.ip.family == libc::n_net_family::IPV4 {
        let [a, b, c, d, ..] = e.ip.bytes;
        SocketAddr::V4(SocketAddrV4::new(Ipv4Addr::new(a, b, c, d), e.port))
    } else {
        SocketAddr::V6(SocketAddrV6::new(Ipv6Addr::from(e.ip.bytes), e.port, 0, e.ip.zone))
    }
}

/// 待つ呼出しの期限：待たないなら [`NOW`]、時間の限りが無ければ `N_CLOCK_NEVER`。
pub(crate) fn deadline(nonblocking: bool, timeout: Option<Duration>) -> u64 {
    if nonblocking {
        return NOW;
    }
    match timeout {
        None => libc::N_CLOCK_NEVER,
        Some(t) => match u64::try_from(t.as_nanos()) {
            Ok(ns) => unsafe { libc::n_clock_after(ns) },
            Err(_) => libc::N_CLOCK_NEVER,
        },
    }
}

/// 待たない形の期限：待つ呼出しの代わりに待たない呼出し（無ければ `not_ready`、std の `WouldBlock`）を呼ぶ。
pub(crate) const NOW: u64 = 0;

/// ハンドル `h` の `events` を期限まで待つ。期限が来れば `TimedOut`（`N_ERR_TIMEOUT`）。
pub(crate) fn wait(h: RawHandle, events: libc::n_event, deadline: u64) -> io::Result<()> {
    cvt(unsafe { libc::n_net_wait(libc::n_handle { handle: h }, events, deadline, NO_CANCEL, 0) }).map(drop)
}

/// TCP の受けたバイト（`n_tcp_receive`、待つなら `n_tcp_receive_until`）。
pub(crate) fn tcp_receive(h: RawHandle, buf: &mut [MaybeUninit<u8>], deadline: u64) -> io::Result<usize> {
    let r = unsafe {
        if deadline == NOW {
            libc::n_tcp_receive(tcp(h), buf.as_mut_ptr().cast(), buf.len())
        } else {
            libc::n_tcp_receive_until(tcp(h), buf.as_mut_ptr().cast(), buf.len(), deadline, NO_CANCEL, 0)
        }
    };
    cvt(r).map(|n| n as usize)
}

/// 送りの輪に入れる（`n_tcp_send`、待つなら `n_tcp_send_until`）。
pub(crate) fn tcp_send(h: RawHandle, buf: &[u8], deadline: u64) -> io::Result<usize> {
    let flags = libc::n_tcp_send_flags(0);
    let r = unsafe {
        if deadline == NOW {
            libc::n_tcp_send(tcp(h), buf.as_ptr(), buf.len(), flags)
        } else {
            libc::n_tcp_send_until(tcp(h), buf.as_ptr(), buf.len(), flags, deadline, NO_CANCEL, 0)
        }
    };
    cvt(r).map(|n| n as usize)
}

/// 立った接続を一つ受ける（`n_tcp_accept`、待つなら `n_tcp_accept_until`）。
pub(crate) fn tcp_accept(h: RawHandle, remote: &mut libc::n_net_endpoint, deadline: u64) -> io::Result<OwnedHandle> {
    let mut accepted = libc::n_tcp { handle: -1 };
    let r = unsafe {
        if deadline == NOW {
            libc::n_tcp_accept(tcp(h), remote, &mut accepted)
        } else {
            libc::n_tcp_accept_until(tcp(h), remote, deadline, NO_CANCEL, 0, &mut accepted)
        }
    };
    owned(r, accepted.handle)
}

/// 次の datagram（`n_udp_receive`、待つなら `n_udp_receive_until`）。
pub(crate) fn udp_receive(
    h: RawHandle,
    buf: &mut [MaybeUninit<u8>],
    info: &mut libc::n_udp_received,
    deadline: u64,
) -> io::Result<usize> {
    let r = unsafe {
        if deadline == NOW {
            libc::n_udp_receive(udp(h), buf.as_mut_ptr().cast(), buf.len(), info)
        } else {
            libc::n_udp_receive_until(udp(h), buf.as_mut_ptr().cast(), buf.len(), info, deadline, NO_CANCEL, 0)
        }
    };
    cvt(r).map(|n| n as usize)
}
