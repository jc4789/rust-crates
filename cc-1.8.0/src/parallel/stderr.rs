#![cfg_attr(target_family = "wasm", allow(unused))]
#[cfg(unix)]
use std::os::unix::io::AsRawFd;
/// Helpers functions for [`ChildStderr`].
use std::process::ChildStderr;

use crate::{Error, ErrorKind};

#[cfg(all(not(unix), not(windows), not(target_family = "wasm"), not(target_os = "nocturne")))]
compile_error!("Only unix and windows support non-blocking pipes! For other OSes, disable the parallel feature.");

#[cfg(unix)]
fn get_flags(fd: std::os::unix::io::BorrowedFd<'_>) -> Result<i32, Error> {
    let flags = unsafe { libc::fcntl(fd.as_raw_fd(), libc::F_GETFL, 0) };
    if flags == -1 {
        Err(Error::new(
            ErrorKind::IOError,
            format!(
                "Failed to get flags for pipe {}: {}",
                fd.as_raw_fd(),
                std::io::Error::last_os_error()
            ),
        ))
    } else {
        Ok(flags)
    }
}

#[cfg(unix)]
fn set_flags(fd: std::os::unix::io::BorrowedFd<'_>, flags: core::ffi::c_int) -> Result<(), Error> {
    if unsafe { libc::fcntl(fd.as_raw_fd(), libc::F_SETFL, flags) } == -1 {
        Err(Error::new(
            ErrorKind::IOError,
            format!(
                "Failed to set flags for pipe {}: {}",
                fd.as_raw_fd(),
                std::io::Error::last_os_error()
            ),
        ))
    } else {
        Ok(())
    }
}

#[cfg(unix)]
pub fn set_non_blocking(pipe: &impl std::os::unix::io::AsFd) -> Result<(), Error> {
    // On Unix, switch the pipe to non-blocking mode.
    // On Windows, we have a different way to be non-blocking.
    let fd = pipe.as_fd();

    let flags = get_flags(fd)?;
    set_flags(fd, flags | libc::O_NONBLOCK)
}

/// Nocturne：子の stderr はチャンネル。次のメッセージの大きさを待たずに見る（n_channel_receive の peek）。無ければ 0、
/// 相手が閉じていれば 1（読みが終わりを言う）。長さ 0 のメッセージは何も運ばないので捨てる。
#[cfg(target_os = "nocturne")]
pub fn bytes_available(stderr: &mut ChildStderr) -> Result<usize, Error> {
    use std::os::nocturne::io::AsRawHandle;
    let channel = libc::n_channel { handle: stderr.as_raw_handle() };
    let look = |options: libc::n_channel_receive_options| unsafe {
        let mut attached = libc::n_handle { handle: -1 };
        libc::n_channel_receive(channel, std::ptr::NonNull::dangling().as_ptr(), 0, &mut attached, options)
    };
    let r = look(libc::n_channel_receive_options::PEEK);
    if r == -(libc::N_ERR_NOT_READY as libc::n_result) {
        Ok(0)
    } else if r == -(libc::N_ERR_CLOSED as libc::n_result) {
        Ok(1)
    } else if r < 0 {
        Err(Error::new(
            ErrorKind::IOError,
            format!("n_channel_receive failed with {}", std::io::Error::from_raw_os_error((-r) as i32)),
        ))
    } else if r == 0 {
        look(libc::n_channel_receive_options::DISCARD);
        Ok(0)
    } else {
        Ok(r as usize)
    }
}

#[cfg(not(target_os = "nocturne"))]
pub fn bytes_available(stderr: &mut ChildStderr) -> Result<usize, Error> {
    let mut bytes_available = 0;
    #[cfg(windows)]
    {
        use ::find_msvc_tools::windows_sys::PeekNamedPipe;
        use std::os::windows::io::AsRawHandle;
        use std::ptr::null_mut;
        if unsafe {
            PeekNamedPipe(
                stderr.as_raw_handle(),
                null_mut(),
                0,
                null_mut(),
                &mut bytes_available,
                null_mut(),
            )
        } == 0
        {
            return Err(Error::new(
                ErrorKind::IOError,
                format!(
                    "PeekNamedPipe failed with {}",
                    std::io::Error::last_os_error()
                ),
            ));
        }
    }
    #[cfg(unix)]
    {
        if unsafe { libc::ioctl(stderr.as_raw_fd(), libc::FIONREAD, &mut bytes_available) } != 0 {
            return Err(Error::new(
                ErrorKind::IOError,
                format!("ioctl failed with {}", std::io::Error::last_os_error()),
            ));
        }
    }
    Ok(bytes_available.try_into().unwrap())
}
