//! UDP：mio の型は std の網の型を待たない形で持つ。

use std::io;
use std::net::{self, SocketAddr};

pub(crate) fn bind(addr: SocketAddr) -> io::Result<net::UdpSocket> {
    let socket = net::UdpSocket::bind(addr)?;
    socket.set_nonblocking(true)?;
    Ok(socket)
}

/// IPv6 の住所に立つ socket は IPv6 だけを受ける（住所の bytes が 0 でも、その family の全部の住所）。
pub(crate) fn only_v6(socket: &net::UdpSocket) -> io::Result<bool> {
    Ok(socket.local_addr()?.is_ipv6())
}
