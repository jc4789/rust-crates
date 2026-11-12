#[cfg(unix)]
mod unix;
#[cfg(unix)]
pub use self::unix::{dimensions, dimensions_stderr, dimensions_stdin, dimensions_stdout};

#[cfg(windows)]
mod windows;
#[cfg(windows)]
pub use self::windows::{dimensions, dimensions_stderr, dimensions_stdin, dimensions_stdout};

#[cfg(target_os = "nocturne")]
mod nocturne;
#[cfg(target_os = "nocturne")]
pub use self::nocturne::{dimensions, dimensions_stderr, dimensions_stdin, dimensions_stdout};

// makes project compilable on unsupported platforms
#[cfg(not(any(unix, windows, target_os = "nocturne")))]
mod unsupported;
#[cfg(not(any(unix, windows, target_os = "nocturne")))]
pub use self::unsupported::{dimensions, dimensions_stderr, dimensions_stdin, dimensions_stdout};
