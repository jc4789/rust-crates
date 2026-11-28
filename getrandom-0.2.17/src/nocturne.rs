//! Implementation for Nocturne: the system's entropy pool (`n_random`).
use crate::Error;
use core::{convert::TryFrom, mem::MaybeUninit, num::NonZeroU32};

pub fn getrandom_inner(mut dest: &mut [MaybeUninit<u8>]) -> Result<(), Error> {
    while !dest.is_empty() {
        // SAFETY: n_random writes at most `dest.len()` bytes to `dest` and returns how many, or -N_ERR_*.
        let res = unsafe { libc::n_random(dest.as_mut_ptr().cast::<u8>(), dest.len()) };
        if res > 0 && (res as usize) <= dest.len() {
            dest = &mut dest[res as usize..];
        } else {
            let err = u32::try_from(-res).ok().and_then(NonZeroU32::new);
            return Err(err.map_or(Error::UNEXPECTED, Error::from));
        }
    }
    Ok(())
}
