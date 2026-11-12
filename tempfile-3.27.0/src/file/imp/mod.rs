#[cfg_attr(any(unix, target_os = "redox", target_os = "wasi"), path = "unix.rs")]
#[cfg_attr(windows, path = "windows.rs")]
#[cfg_attr(target_os = "nocturne", path = "nocturne.rs")]
#[cfg_attr(
    not(any(unix, target_os = "redox", target_os = "wasi", windows, target_os = "nocturne")),
    path = "other.rs"
)]
mod platform;

pub use self::platform::*;
