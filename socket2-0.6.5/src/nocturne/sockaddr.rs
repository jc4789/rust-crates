use std::net::{SocketAddr, SocketAddrV4, SocketAddrV6};

use crate::Domain;

/// socket の住所。std の [`SocketAddr`]、[`SocketAddrV4`]、[`SocketAddrV6`] から作る。
///
/// Nocturne では IP の住所だけ：カーネルの網の住所は IPv4 と IPv6 の family（`struct kabi_net_endpoint`）で、ほかの
/// 住所の族は無い。
#[derive(Clone, PartialEq, Eq, Hash, Debug)]
pub struct SockAddr {
    addr: SocketAddr,
}

impl SockAddr {
    /// 住所の `Domain`。
    pub const fn domain(&self) -> Domain {
        Domain::for_address(self.addr)
    }

    /// IPv4 の住所か。
    pub const fn is_ipv4(&self) -> bool {
        self.addr.is_ipv4()
    }

    /// IPv6 の住所か。
    pub const fn is_ipv6(&self) -> bool {
        self.addr.is_ipv6()
    }

    /// std の住所。いつも有る。
    pub fn as_socket(&self) -> Option<SocketAddr> {
        Some(self.addr)
    }

    /// IPv4 の住所なら、その住所。
    pub fn as_socket_ipv4(&self) -> Option<SocketAddrV4> {
        match self.addr {
            SocketAddr::V4(addr) => Some(addr),
            SocketAddr::V6(_) => None,
        }
    }

    /// IPv6 の住所なら、その住所。
    pub fn as_socket_ipv6(&self) -> Option<SocketAddrV6> {
        match self.addr {
            SocketAddr::V6(addr) => Some(addr),
            SocketAddr::V4(_) => None,
        }
    }

    pub(crate) const fn socket(&self) -> SocketAddr {
        self.addr
    }
}

impl From<SocketAddr> for SockAddr {
    fn from(addr: SocketAddr) -> SockAddr {
        SockAddr { addr }
    }
}

impl From<SocketAddrV4> for SockAddr {
    fn from(addr: SocketAddrV4) -> SockAddr {
        SockAddr { addr: SocketAddr::V4(addr) }
    }
}

impl From<SocketAddrV6> for SockAddr {
    fn from(addr: SocketAddrV6) -> SockAddr {
        SockAddr { addr: SocketAddr::V6(addr) }
    }
}
