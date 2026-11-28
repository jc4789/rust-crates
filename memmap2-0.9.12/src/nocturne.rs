//! Nocturne：文書の頁の写像（Nocturne の docs/nocturne-native-abi.md §7）。
//!
//! 読む写像は `n_document_map` の頁（読むハンドルが読む版の頁で、初めて触れたときに文書から読まれ、終わりの先は 0）を
//! `n_shared_map` で写す。私的な写像（`map_copy`）は、新しい頁へ文書を読んだもの：書いても
//! 文書は変わらない。文書を書く共有の写像は ABI に無い（`n_document_map` は変わりうるハンドルを断る）ので、
//! `map_mut` は `Unsupported`。名の無い写像は `n_memory_reserve` の 0 の頁（全体を commit する）。
//! 実行できる頁は ABI のコードの領域（`n_code_*`）だけが作り、書けた頁を後から実行にする口は無いので、
//! `map_exec` と `make_exec` は `Unsupported`。
use std::io;
use std::os::nocturne::io::RawHandle;
use std::ptr::NonNull;

const PAGE: usize = libc::N_PAGE_BYTES as usize;

pub struct MmapInner {
    /// 写した頁の頭（`mapped` が 0 なら写していない）。
    base: *mut u8,
    /// 写した頁のバイト（頁の倍数）。
    mapped: usize,
    /// 頭の頁の中の、写像の始まり。
    offset: usize,
    len: usize,
}

/// 負の `n_result`（`-N_ERR_*`）を std の OS の誤り（正の `N_ERR_*`）にする。
fn check(r: libc::n_result) -> io::Result<u64> {
    if r < 0 { Err(io::Error::from_raw_os_error((-r).clamp(1, i32::MAX as i64) as i32)) } else { Ok(r as u64) }
}

fn unsupported_exec() -> io::Error {
    io::Error::new(
        io::ErrorKind::Unsupported,
        "Nocturne で実行できる頁を作るのはコードの領域（n_code_install）だけで、写像を実行にはできない",
    )
}

fn pages(bytes: usize) -> io::Result<usize> {
    bytes.checked_add(PAGE - 1).map(|b| b & !(PAGE - 1)).ok_or_else(|| io::Error::from(io::ErrorKind::OutOfMemory))
}

impl MmapInner {
    fn empty() -> MmapInner {
        MmapInner { base: NonNull::dangling().as_ptr(), mapped: 0, offset: 0, len: 0 }
    }

    /// 文書の [offset, offset + len) の読む頁。
    fn document(len: usize, file: RawHandle, offset: u64) -> io::Result<MmapInner> {
        if len == 0 {
            return Ok(MmapInner::empty());
        }
        let within = (offset % PAGE as u64) as usize;
        let mapped = pages(len.checked_add(within).ok_or_else(|| io::Error::from(io::ErrorKind::OutOfMemory))?)?;
        let mut shared = libc::n_shared { handle: -1 };
        check(unsafe { libc::n_document_map(document(file), offset - within as u64, mapped, &mut shared) })?;
        let r = unsafe { libc::n_shared_map(shared, mapped, libc::n_memory_access::READ) };
        unsafe { libc::n_handle_close(libc::n_handle { handle: shared.handle }) };
        let at = check(r)? as usize;
        Ok(MmapInner { base: std::ptr::with_exposed_provenance_mut(at), mapped, offset: within, len })
    }

    /// 名の無い 0 の頁（書ける）。
    fn fresh(len: usize) -> io::Result<MmapInner> {
        if len == 0 {
            return Ok(MmapInner::empty());
        }
        let mapped = pages(len)?;
        let at = check(unsafe {
            libc::n_memory_reserve(mapped, 0, libc::n_memory_access::READ_WRITE, libc::n_memory_reserve_options(0))
        })? as usize;
        Ok(MmapInner { base: std::ptr::with_exposed_provenance_mut(at), mapped, offset: 0, len })
    }

    /// 文書の [offset, offset + len) を読んだ私的な頁（書ける。終わりの先は 0）。
    fn copy(len: usize, file: RawHandle, offset: u64) -> io::Result<MmapInner> {
        let inner = MmapInner::fresh(len)?;
        let mut done = 0;
        while done < len {
            let at = offset.checked_add(done as u64).ok_or_else(|| io::Error::from(io::ErrorKind::InvalidInput))?;
            let got = check(unsafe {
                libc::n_document_read_at(document(file), at, inner.base.add(done), len - done)
            })?;
            if got == 0 {
                break;
            }
            done += got as usize;
        }
        Ok(inner)
    }

    pub fn map(
        len: usize,
        file: RawHandle,
        offset: u64,
        _populate: bool,
        _no_reserve: bool,
        _probe_handle: bool,
    ) -> io::Result<MmapInner> {
        MmapInner::document(len, file, offset)
    }

    pub fn map_exec(
        _len: usize,
        _file: RawHandle,
        _offset: u64,
        _populate: bool,
        _no_reserve: bool,
        _probe_handle: bool,
    ) -> io::Result<MmapInner> {
        Err(unsupported_exec())
    }

    pub fn map_mut(_: usize, _: RawHandle, _: u64, _: bool, _: bool, _: bool) -> io::Result<MmapInner> {
        Err(io::Error::new(io::ErrorKind::Unsupported, "Nocturne の文書に書く共有の写像は無い（n_document_map は読むだけ）"))
    }

    pub fn map_copy(
        len: usize,
        file: RawHandle,
        offset: u64,
        _populate: bool,
        _no_reserve: bool,
        _probe_handle: bool,
    ) -> io::Result<MmapInner> {
        MmapInner::copy(len, file, offset)
    }

    pub fn map_copy_read_only(
        len: usize,
        file: RawHandle,
        offset: u64,
        _populate: bool,
        _no_reserve: bool,
        _probe_handle: bool,
    ) -> io::Result<MmapInner> {
        MmapInner::document(len, file, offset)
    }

    pub fn map_anon(len: usize, _stack: bool, _populate: bool, _huge: Option<u8>, _no_reserve: bool) -> io::Result<MmapInner> {
        MmapInner::fresh(len)
    }

    /// 読む写像の頁は、ハンドルを開いた時に最後に保存された版の頁（READ のハンドルはその版を読み続ける）なので、
    /// 写した後に変わらない。範囲が文書の中にあれば安全。
    pub fn check_safe_to_map(file: RawHandle, offset: u64, len: usize) -> Result<(), crate::MapIfSafeError> {
        let size = file_len(file).map_err(crate::MapIfSafeError::new_not_safe)?;
        let end = offset.checked_add(len as u64).ok_or_else(|| {
            crate::MapIfSafeError::new_map_failed(io::Error::new(io::ErrorKind::InvalidInput, "mapping region overflows u64"))
        })?;
        if end > size {
            return Err(crate::MapIfSafeError::new_not_safe(io::Error::new(
                io::ErrorKind::InvalidInput,
                format!("map request is not safe: offset + length ({end}) exceeds the size of the document ({size})"),
            )));
        }
        Ok(())
    }

    /// 文書を書く写像は無いので、送るものは無い。
    pub fn flush(&self, _: usize, _: usize) -> io::Result<()> {
        Ok(())
    }

    pub fn flush_async(&self, _: usize, _: usize) -> io::Result<()> {
        Ok(())
    }

    fn protect(&mut self, access: libc::n_memory_access) -> io::Result<()> {
        if self.mapped == 0 {
            return Ok(());
        }
        check(unsafe { libc::n_memory_protect(self.base.expose_provenance(), self.mapped, access) }).map(|_| ())
    }

    pub fn make_read_only(&mut self) -> io::Result<()> {
        self.protect(libc::n_memory_access::READ)
    }

    /// 実行できる頁はコードの領域（`n_code_install`）だけが作る。私的な頁は実行にできない。
    pub fn make_exec(&mut self) -> io::Result<()> {
        Err(unsupported_exec())
    }

    /// 文書の頁は読むだけの写像なので、n_memory_protect が断る。
    pub fn make_mut(&mut self) -> io::Result<()> {
        self.protect(libc::n_memory_access::READ_WRITE)
    }

    #[inline]
    pub fn ptr(&self) -> *const u8 {
        unsafe { self.base.add(self.offset) }
    }

    #[inline]
    pub fn mut_ptr(&mut self) -> *mut u8 {
        unsafe { self.base.add(self.offset) }
    }

    #[inline]
    pub fn len(&self) -> usize {
        self.len
    }
}

impl Drop for MmapInner {
    fn drop(&mut self) {
        if self.mapped != 0 {
            unsafe { libc::n_memory_release(self.base.expose_provenance(), self.mapped) };
        }
    }
}

unsafe impl Sync for MmapInner {}
unsafe impl Send for MmapInner {}

fn document(file: RawHandle) -> libc::n_document {
    libc::n_document { handle: file }
}

pub fn file_len(file: RawHandle) -> io::Result<u64> {
    let mut size = 0u64;
    check(unsafe { libc::n_document_size(document(file), &mut size) })?;
    Ok(size)
}
