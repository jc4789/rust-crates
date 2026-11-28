//! Nocturne：錠は文書の全部の錠（`n_document_claim`）、大きさは C: の大きさ（`n_store_space`）。
//!
//! 錠は開いたハンドルごとで、同じハンドルがもう一度取ると種類が変わる（flock と同じ）。ハンドルを閉じれば
//! 錠も終わる。C: は一つなので、パスはどれも同じ C: を言う。

use crate::FsStats;

use std::io::{Error, Result};
use std::os::nocturne::io::RawHandle;
use std::path::Path;

/// 文書の全部の錠。待たずに取れなければ `Ok(false)`。
pub(crate) fn claim(h: RawHandle, how: libc::n_document_claim_kind, wait: bool) -> Result<bool> {
    let document = libc::n_document { handle: h };
    let r = unsafe { libc::n_document_claim(document, 0, libc::N_DOCUMENT_WHOLE, how, wait as u8) };
    if r >= 0 {
        Ok(true)
    } else if !wait && r == -(libc::N_ERR_NOT_READY as libc::n_result) {
        Ok(false)
    } else {
        Err(Error::from_raw_os_error((-r) as i32))
    }
}

pub(crate) fn release(h: RawHandle) -> Result<()> {
    let r = unsafe { libc::n_document_release(libc::n_document { handle: h }, 0, libc::N_DOCUMENT_WHOLE) };
    if r < 0 {
        Err(Error::from_raw_os_error((-r) as i32))
    } else {
        Ok(())
    }
}

/// 錠の型の関数：`$handle` は文書のハンドルを借りる式。
macro_rules! lock_impl {
    ($file:ty, |$f:ident| $handle:expr) => {
        fn raw(file: &$file) -> std::os::nocturne::io::RawHandle {
            let $f = file;
            $handle
        }

        pub fn lock_shared(file: &$file) -> std::io::Result<()> {
            crate::nocturne::claim(raw(file), libc::n_document_claim_kind::SHARED, true).map(|_| ())
        }

        pub fn lock_exclusive(file: &$file) -> std::io::Result<()> {
            crate::nocturne::claim(raw(file), libc::n_document_claim_kind::EXCLUSIVE, true).map(|_| ())
        }

        pub fn try_lock_shared(file: &$file) -> std::io::Result<bool> {
            crate::nocturne::claim(raw(file), libc::n_document_claim_kind::SHARED, false)
        }

        pub fn try_lock_exclusive(file: &$file) -> std::io::Result<bool> {
            crate::nocturne::claim(raw(file), libc::n_document_claim_kind::EXCLUSIVE, false)
        }

        pub fn unlock(file: &$file) -> std::io::Result<()> {
            crate::nocturne::release(raw(file))
        }
    };
}

/// C: の項目は block の数を見せない：割り当てられた大きさは文書の長さを block の倍数へ上げたもの。
fn allocated(len: u64) -> Result<u64> {
    let block = statvfs(Path::new("C:\\"))?.allocation_granularity;
    Ok(len.div_ceil(block) * block)
}

/// 前もって場所を取る呼出しは無い：長さを伸ばす（伸びた所は 0 を読む）。
macro_rules! sync_allocate {
    ($file:ty) => {
        pub fn allocate(file: &$file, len: u64) -> std::io::Result<()> {
            if len > file.metadata()?.len() {
                file.set_len(len)
            } else {
                Ok(())
            }
        }

        pub fn allocated_size(file: &$file) -> std::io::Result<u64> {
            crate::nocturne::allocated(file.metadata()?.len())
        }
    };
}

macro_rules! async_allocate {
    ($file:ty) => {
        pub async fn allocate(file: &$file, len: u64) -> std::io::Result<()> {
            if len > file.metadata().await?.len() {
                file.set_len(len).await
            } else {
                Ok(())
            }
        }

        pub async fn allocated_size(file: &$file) -> std::io::Result<u64> {
            crate::nocturne::allocated(file.metadata().await?.len())
        }
    };
}

pub(crate) mod sync_impl {
    cfg_sync! {
        pub(crate) mod std_impl {
            use std::fs::File;
            use std::os::nocturne::io::AsRawHandle;

            lock_impl!(File, |f| f.as_raw_handle());
            sync_allocate!(File);
        }
    }

    cfg_fs_err2! {
        pub(crate) mod fs_err2_impl {
            use fs_err2::File;
            use std::os::nocturne::io::AsRawHandle;

            lock_impl!(File, |f| f.file().as_raw_handle());
            sync_allocate!(File);
        }
    }

    cfg_fs_err3! {
        pub(crate) mod fs_err3_impl {
            use fs_err3::File;
            use std::os::nocturne::io::AsRawHandle;

            lock_impl!(File, |f| f.file().as_raw_handle());
            sync_allocate!(File);
        }
    }
}

pub(crate) mod async_impl {
    cfg_tokio! {
        pub(crate) mod tokio_impl {
            use std::os::nocturne::io::AsRawHandle;
            use tokio::fs::File;

            lock_impl!(File, |f| f.as_raw_handle());
            async_allocate!(File);
        }
    }

    cfg_fs_err2_tokio! {
        pub(crate) mod fs_err2_tokio_impl {
            use fs_err2::tokio::File;
            use std::os::nocturne::io::AsRawHandle;

            lock_impl!(File, |f| f.file().as_raw_handle());
            async_allocate!(File);
        }
    }

    cfg_fs_err3_tokio! {
        pub(crate) mod fs_err3_tokio_impl {
            use fs_err3::tokio::File;
            use std::os::nocturne::io::AsRawHandle;

            lock_impl!(File, |f| f.file().as_raw_handle());
            async_allocate!(File);
        }
    }
}

pub fn lock_error() -> Error {
    Error::from_raw_os_error(libc::N_ERR_NOT_READY as i32)
}

pub fn statvfs(_path: impl AsRef<Path>) -> Result<FsStats> {
    let mut s = libc::n_store_usage::default();
    let r = unsafe { libc::n_store_space(&mut s) };
    if r < 0 {
        return Err(Error::from_raw_os_error((-r) as i32));
    }
    Ok(FsStats {
        free_space: s.total - s.used,
        available_space: s.available,
        total_space: s.total,
        allocation_granularity: s.block as u64,
    })
}
