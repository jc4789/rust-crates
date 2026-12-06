//! Nocturne：システムのエントロピー（`n_random`、Nocturne の docs/nocturne-native-abi.md §8）。
use crate::Error;
use core::mem::MaybeUninit;

pub use crate::util::{inner_u32, inner_u64};

#[inline]
pub fn fill_inner(dest: &mut [MaybeUninit<u8>]) -> Result<(), Error> {
    // SAFETY: n_random は dest の長さだけを全部書くか、何も書かずに負の結果を返す。
    let res = unsafe { libc::n_random(dest.as_mut_ptr().cast::<u8>(), dest.len() as u64) };
    if res < 0 {
        let code = i32::try_from(res).map_err(|_| Error::UNEXPECTED)?;
        return Err(Error::from_neg_error_code(code));
    }
    Ok(())
}
