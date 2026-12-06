//! Nocturne: a command host sends an interrupt (`N_COMMAND_INTERRUPT_SCHEMA`) on the
//! `ctrl` channel attached to `N_COMMAND_START_SCHEMA`. Nocturne has no signals.

use core::mem::size_of;
use core::ptr;
use std::io;

/// Platform specific error type
pub type Error = io::Error;

/// Platform specific signal type: Nocturne has no other events of this kind.
pub type Signal = std::convert::Infallible;

const N_COMMAND_START_SCHEMA: libc::n_schema = libc::n_schema {
    lo: 0x5a7e_3c91_d42b_8103,
    hi: 0x9c41_f20e_67a8_3d51,
};

#[repr(C)]
#[derive(Copy, Clone)]
struct CommandStart {
    flags: u64,
    args: libc::n_frame_slice,
    cwd: u64,
    cwd_path: libc::n_frame_slice,
    out: u64,
    r#in: u64,
    ctrl: u64,
    volume: u64,
}

fn ctrl_channel() -> Option<(libc::n_handle, libc::n_handle)> {
    unsafe {
        let sf = libc::n_process_startup();
        if sf.is_null() {
            return None;
        }
        let sf = &*sf;
        if sf.frame.is_null()
            || !libc::n_frame_fits(sf.frame, sf.frame_bytes)
            || !libc::n_frame_is(sf.frame, N_COMMAND_START_SCHEMA)
            || (*sf.frame).payload_bytes < size_of::<CommandStart>() as u64
        {
            return None;
        }
        let start = &*libc::n_frame_payload(sf.frame).cast::<CommandStart>();
        if start.ctrl == 0 || start.ctrl > sf.handle_count || sf.handles.is_null() {
            return None;
        }
        let ch = *sf.handles.add((start.ctrl - 1) as usize);
        if ch == 0 {
            return None;
        }
        Some((ch, sf.job))
    }
}

/// Nothing is registered: the control channel is delivered in the startup frame.
///
/// # Errors
/// None.
#[inline]
pub unsafe fn init_os_handler(_overwrite: bool) -> Result<(), Error> {
    Ok(())
}

/// Blocks until an interrupt frame is received on the command `ctrl` channel.
/// Programs without a `ctrl` channel block forever.
///
/// # Errors
/// Will return an error if the channel or completion queue fails.
#[inline]
pub unsafe fn block_ctrl_c() -> Result<(), Error> {
    let Some((channel, job)) = ctrl_channel() else {
        loop {
            std::thread::park();
        }
    };
    let mut cq: libc::n_handle = 0;
    let ty = libc::n_text {
        utf8_ptr: libc::N_TYPE_COMPLETION_QUEUE.as_ptr(),
        byte_len: (libc::N_TYPE_COMPLETION_QUEUE.len() - 1) as u64,
    };
    let r = unsafe { libc::n_object_create(ty, job, ptr::null(), &mut cq) };
    if r < 0 {
        return Err(io::Error::from_raw_os_error((-r) as i32));
    }
    let watch_r = unsafe { libc::n_handle_watch(channel, libc::N_CHANNEL_RECEIVABLE, cq, 1) };
    if watch_r < 0 {
        unsafe { libc::n_handle_close(cq) };
        return Err(io::Error::from_raw_os_error((-watch_r) as i32));
    }
    let mut buf = [0u64; 32];
    let res = loop {
        let received = unsafe {
            libc::n_channel_receive(
                channel,
                buf.as_mut_ptr().cast::<libc::n_frame>(),
                (buf.len() * size_of::<u64>()) as u64,
                libc::N_CHANNEL_DISCARD,
            )
        };
        if received >= 0 {
            break Ok(());
        }
        if received != -(libc::N_ERR_NOT_READY as libc::n_result) {
            break Err(io::Error::from_raw_os_error((-received) as i32));
        }
        let mut comp = libc::n_completion::default();
        let waited = unsafe { libc::n_cq_wait(cq, &mut comp, 1, 1, libc::N_CLOCK_NEVER) };
        if waited < 0 {
            break Err(io::Error::from_raw_os_error((-waited) as i32));
        }
    };
    unsafe { libc::n_handle_close(cq) };
    res
}
