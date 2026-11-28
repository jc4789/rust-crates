//! TCP：mio の型は std の網の型を待たない形（`set_nonblocking(true)`：待たない呼出し。取るもの、送る場所、
//! 受ける接続が無ければ `WouldBlock`）で持つ。

use std::io;
use std::net::{self, SocketAddr};
use std::os::nocturne::io::{FromRawHandle, OwnedHandle};

use super::cvt;

/// std の住所からカーネルの端（`struct n_net_endpoint`）へ。IPv6 の `scope_id` は zone（adapter の id）。
fn endpoint(addr: SocketAddr) -> libc::n_net_endpoint {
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

/// 待たない能動の open（`n_tcp_connect`）：<SYN> を出したところで返り、握手が終わる（成っても成らなくても）と
/// 送れる（イベントの sendable）。その結果は `take_error`（`n_tcp_result`）が言う。宛先の近隣を尋ねる間もカーネルが
/// <SYN> を持ち、呼出しは待たない。
pub(crate) fn connect(addr: SocketAddr) -> io::Result<net::TcpStream> {
    let remote = endpoint(addr);
    let mut opened = libc::n_tcp { handle: -1 };
    cvt(unsafe { libc::n_tcp_connect(&remote, std::ptr::null(), &mut opened) })?;
    // SAFETY: n_tcp_connect が開いたハンドルで、ほかに持ち主は無い。
    let stream = net::TcpStream::from(unsafe { OwnedHandle::from_raw_handle(opened.handle) });
    stream.set_nonblocking(true)?;
    Ok(stream)
}

pub(crate) fn listen(addr: SocketAddr) -> io::Result<net::TcpListener> {
    let listener = net::TcpListener::bind(addr)?;
    listener.set_nonblocking(true)?;
    Ok(listener)
}

pub(crate) fn accept(listener: &net::TcpListener) -> io::Result<(net::TcpStream, SocketAddr)> {
    let (stream, addr) = listener.accept()?;
    stream.set_nonblocking(true)?;
    Ok((stream, addr))
}
