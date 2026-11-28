//! Nocturne: a terminal sends Ctrl+C to the program it runs as a message on the program's interrupts
//! channel (`n_interrupts`, the `interrupts` of its `struct n_launch`). Nocturne has no signals.

use std::io;

/// Platform specific error type
pub type Error = io::Error;

/// Platform specific signal type: Nocturne has no other events of this kind.
pub type Signal = std::convert::Infallible;

/// Nothing is registered: the interrupts channel is the program's from its start.
///
/// # Errors
/// None.
#[inline]
pub unsafe fn init_os_handler(_overwrite: bool) -> Result<(), Error> {
    Ok(())
}

/// Blocks until a Ctrl-C message is received. A program that no terminal runs gets none and blocks
/// for ever.
///
/// # Errors
/// Will return an error if the channel fails.
#[inline]
pub unsafe fn block_ctrl_c() -> Result<(), Error> {
    let mut channel = libc::n_channel { handle: -1 };
    if unsafe { libc::n_interrupts(&mut channel) } < 0 {
        loop {
            std::thread::park();
        }
    }
    let mut message = [0u8; 64];
    loop {
        let mut attached = libc::n_handle { handle: -1 };
        let received = unsafe {
            libc::n_channel_receive(
                channel,
                message.as_mut_ptr(),
                message.len(),
                &mut attached,
                libc::n_channel_receive_options::DISCARD,
            )
        };
        if received >= 0 {
            return Ok(());
        }
        if received != -(libc::N_ERR_NOT_READY as libc::n_result) {
            return Err(io::Error::from_raw_os_error((-received) as i32));
        }
        let waited = unsafe { libc::n_channel_wait(channel, libc::N_CLOCK_NEVER) };
        if waited < 0 {
            return Err(io::Error::from_raw_os_error((-waited) as i32));
        }
    }
}
