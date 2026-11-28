//! Nocturne のカーネルの網（`common/net_abi.h` の `SYS_NET_*`）の部品。
//!
//! カーネルの socket はハンドル（`KABI_KIND_TCP`、`KABI_KIND_UDP`）で、開く呼出しが一つずつある：能動の open
//! （`tcp_connect_start`）、受動の open（`tcp_listen`）、受けた接続（`tcp_accept`）、UDP（`udp_open`）。
//! 住所は IPv4 と IPv6 を同じ型で持つ（`struct kabi_net_endpoint`）。`Type`・`Protocol` の値はカーネルに渡らず、この
//! crate の中の区別に使う。`Domain` の値は住所の family（`KABI_NET_IPV4`、`KABI_NET_IPV6`）と同じ数。

use std::io;
use std::mem::MaybeUninit;
use std::net::{Ipv4Addr, Ipv6Addr, SocketAddr, SocketAddrV4, SocketAddrV6};
use std::os::nocturne::io::{FromRawHandle, OwnedHandle, RawHandle};
use std::time::Duration;

pub(crate) use libc::c_int;

pub(crate) use self::tag::*;

mod tag {
    use super::c_int;

    /// 住所の family（`enum kabi_net_family`）。
    pub(crate) const DOMAIN_IPV4: c_int = libc::KABI_NET_IPV4 as c_int;
    pub(crate) const DOMAIN_IPV6: c_int = libc::KABI_NET_IPV6 as c_int;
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

/// 取り消しの channel を渡さない待ち。
pub(crate) const NO_CANCEL: libc::n_handle = -1;

pub(crate) fn cvt(r: libc::n_result) -> io::Result<u64> {
    if r < 0 {
        Err(io::Error::from_raw_os_error((-r).clamp(1, i32::MAX as i64) as i32))
    } else {
        Ok(r as u64)
    }
}

/// 負の `KABI_ERR_*` の誤り。
pub(crate) fn error(code: u32) -> io::Error {
    io::Error::from_raw_os_error(code as i32)
}

/// 網の呼出しが開いた新しいハンドル。
pub(crate) fn owned(h: libc::n_handle) -> io::Result<OwnedHandle> {
    let h = cvt(h.into())? as RawHandle;
    // SAFETY: 呼出しが開いたハンドルで、ほかに持ち主は無い。
    Ok(unsafe { OwnedHandle::from_raw_handle(h) })
}

pub(crate) fn unsupported<T>(why: &'static str) -> io::Result<T> {
    Err(io::Error::new(io::ErrorKind::Unsupported, why))
}

/// std の住所からカーネルの端へ。IPv6 の `scope_id` は zone（adapter の id）。`flowinfo` は端に欄が無く、渡らない。
pub(crate) fn endpoint(addr: SocketAddr) -> libc::kabi_net_endpoint {
    let mut out = libc::kabi_net_endpoint::default();
    match addr {
        SocketAddr::V4(a) => {
            out.ip.family = libc::KABI_NET_IPV4 as u8;
            out.ip.bytes[..4].copy_from_slice(&a.ip().octets());
        }
        SocketAddr::V6(a) => {
            out.ip.family = libc::KABI_NET_IPV6 as u8;
            out.ip.bytes = a.ip().octets();
            out.ip.zone = a.scope_id();
        }
    }
    out.port = addr.port();
    out
}

/// 両方の family の全部の住所の `port`（`KABI_NET_ANY`）。
pub(crate) fn endpoint_any(port: u16) -> libc::kabi_net_endpoint {
    let mut out = libc::kabi_net_endpoint::default();
    out.ip.family = libc::KABI_NET_ANY as u8;
    out.port = port;
    out
}

/// カーネルの端から std の住所へ。住所の無い端（`KABI_NET_ANY`：両方の family の全部の住所）は `[::]`。
pub(crate) fn from_native(e: &libc::kabi_net_endpoint) -> SocketAddr {
    if e.ip.family as libc::kabi_net_family == libc::KABI_NET_IPV4 {
        let [a, b, c, d, ..] = e.ip.bytes;
        SocketAddr::V4(SocketAddrV4::new(Ipv4Addr::new(a, b, c, d), e.port))
    } else {
        SocketAddr::V6(SocketAddrV6::new(Ipv6Addr::from(e.ip.bytes), e.port, 0, e.ip.zone))
    }
}

/// 待つ呼出しの期限：待たないなら過ぎた期限（0）、時間の限りが無ければ `KABI_CLOCK_NEVER`。
pub(crate) fn deadline(nonblocking: bool, timeout: Option<Duration>) -> u64 {
    if nonblocking {
        return 0;
    }
    match timeout {
        None => libc::KABI_CLOCK_NEVER,
        Some(t) => match u64::try_from(t.as_nanos()) {
            Ok(ns) => unsafe { libc::n_clock_after(ns) },
            Err(_) => libc::KABI_CLOCK_NEVER,
        },
    }
}

/// ハンドル `h` の `events` を期限まで待つ。期限が来れば `TimedOut`（`KABI_ERR_TIMEOUT`）。
pub(crate) fn wait(h: RawHandle, events: u32, deadline: u64) -> io::Result<()> {
    match unsafe { libc::n_net_wait(h, events, deadline, NO_CANCEL) } {
        0 => Err(error(libc::KABI_ERR_TIMEOUT)),
        r => cvt(r).map(drop),
    }
}
