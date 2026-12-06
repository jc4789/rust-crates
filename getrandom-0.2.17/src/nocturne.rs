//! Implementation for Nocturne: the system's entropy pool (`n_random`).
use crate::Error;
use core::{convert::TryFrom, mem::MaybeUninit, num::NonZeroU32};

pub fn getrandom_inner(dest: &mut [MaybeUninit<u8>]) -> Result<(), Error> {
    if dest.is_empty() {
        return Ok(());
    }
    // SAFETY: n_random fills `dest.len()` bytes and returns 0 on success or -N_ERR_* on failure.
    let res = unsafe { libc::n_random(dest.as_mut_ptr().cast::<u8>(), dest.len() as u64) };
    if res < 0 {
        let err = u32::try_from(-res).ok().and_then(NonZeroU32::new);
        return Err(err.map_or(Error::UNEXPECTED, Error::from));
    }
    Ok(())
}
