//! Nocturne：カーネルの事象の待ち行列（docs/nocturne-native-abi.md §6）の上の `Poll`。
//!
//! Nocturne は UNIX でも POSIX でもない。待つものは全部、種類つきのハンドル（§1）で、待ち行列
//! （`n_events_*`）がハンドルの関心事を見張る。網は `tcp_*`・`udp_*` のハンドル（`common/net_abi.h` の
//! `SYS_NET_*`）。

/// 負の `n_result`（`-KABI_ERR_*`）を std の OS の誤り（正の `KABI_ERR_*`）にする。std の Nocturne の項が
/// `KABI_ERR_NOT_READY` を `WouldBlock` に、ほかの番号をそれぞれの種類に読む。
pub(crate) fn cvt(r: libc::n_result) -> std::io::Result<u64> {
    if r < 0 {
        Err(std::io::Error::from_raw_os_error((-r).clamp(1, i32::MAX as i64) as i32))
    } else {
        Ok(r as u64)
    }
}

mod selector;
pub(crate) use self::selector::{event, Event, Events, Selector, Waker};

cfg_io_source! {
    mod io_source;
    pub(crate) use self::io_source::IoSourceState;
}

#[cfg(feature = "os-ext")]
mod handle;
#[cfg(feature = "os-ext")]
pub use self::handle::HandleSource;

cfg_net! {
    pub(crate) mod tcp;
    pub(crate) mod udp;
}
