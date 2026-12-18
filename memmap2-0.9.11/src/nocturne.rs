//! Nocturne：ファイルの頁の写像（現行 64 bit ネイティブ ABI：`core/memory.h`・`core/store.h`）。
//!
//! 読む写像は `N_SECTION_FILE` セクションを `n_object_create` で作り `n_section_map` で写す。
//! 私的な写像（`map_copy`）は `n_memory_reserve` の無名頁へ `N_STORE_READ` で読む。
//! 実行可能な頁は `n_code_install` 経由でのみ作られるため、`map_exec` と `make_exec` は `Unsupported`。

use core::ffi::c_void;
use core::mem::size_of;
use core::ptr::{self, NonNull};
use std::io;
use std::os::nocturne::io::RawHandle;

#[repr(C)]
struct SectionCreateFrame {
    head: libc::n_frame,
    payload: libc::n_section_create,
    handle: libc::n_handle,
}

pub struct MmapInner {
    /// 写した頁の頭（`mapped` が 0 なら写していない）。
    base: *mut u8,
    /// 写した頁のバイト（頁の倍数）。
    mapped: usize,
    /// 頭の頁の中の、写像の始まり。
    offset: usize,
    len: usize,
}

fn check(r: libc::n_result) -> io::Result<u64> {
    if r < 0 {
        Err(io::Error::from_raw_os_error((-r).clamp(1, i32::MAX as i64) as i32))
    } else {
        Ok(r as u64)
    }
}

fn page_bytes() -> usize {
    let p = unsafe { libc::n_memory_page_bytes() } as usize;
    if p == 0 { 4096 } else { p }
}

fn current_job() -> libc::n_handle {
    let sf = unsafe { libc::n_process_startup() };
    if sf.is_null() { 0 } else { unsafe { (*sf).job } }
}

fn unsupported_exec() -> io::Error {
    io::Error::new(
        io::ErrorKind::Unsupported,
        "Nocturne で実行できる頁を作るのはコードの領域（n_code_install）だけで、写像を実行にはできない",
    )
}

fn pages(bytes: usize, page: usize) -> io::Result<usize> {
    bytes
        .checked_add(page - 1)
        .map(|b| b & !(page - 1))
        .ok_or_else(|| io::Error::from(io::ErrorKind::OutOfMemory))
}

impl MmapInner {
    fn empty() -> MmapInner {
        MmapInner {
            base: NonNull::dangling().as_ptr(),
            mapped: 0,
            offset: 0,
            len: 0,
        }
    }

    /// ファイルの [offset, offset + len) の読む頁（`N_SECTION_FILE` + `n_section_map`）。
    fn document(len: usize, file: RawHandle, offset: u64) -> io::Result<MmapInner> {
        if len == 0 {
            return Ok(MmapInner::empty());
        }
        let page = page_bytes();
        let within = (offset % page as u64) as usize;
        let mapped = pages(
            len.checked_add(within)
                .ok_or_else(|| io::Error::from(io::ErrorKind::OutOfMemory))?,
            page,
        )?;
        let req = SectionCreateFrame {
            head: unsafe {
                libc::n_frame_head(
                    libc::N_SECTION_CREATE_SCHEMA,
                    size_of::<libc::n_section_create>() as u64,
                    1,
                )
            },
            payload: libc::n_section_create {
                kind: libc::N_SECTION_FILE,
                bytes: mapped as u64,
                flags: 0,
                source: 1,
                offset: offset - within as u64,
                cache: 0,
                numa: 0,
                ranges: libc::n_frame_slice::default(),
            },
            handle: file,
        };
        let frames = libc::n_frames {
            params: &raw const req.head,
            params_bytes: size_of::<SectionCreateFrame>() as u64,
            answer: ptr::null_mut(),
            answer_bytes: 0,
        };
        let ty = libc::n_text {
            utf8_ptr: libc::N_TYPE_SECTION.as_ptr(),
            byte_len: (libc::N_TYPE_SECTION.len() - 1) as u64,
        };
        let mut section: libc::n_handle = 0;
        let create_r = unsafe { libc::n_object_create(ty, current_job(), &frames, &mut section) };
        if create_r >= 0 {
            let mut at: *mut c_void = ptr::null_mut();
            let map_r = unsafe {
                libc::n_section_map(section, 0, 0, mapped as u64, libc::N_MEMORY_READ, &mut at)
            };
            unsafe { libc::n_handle_close(section) };
            if map_r >= 0 && !at.is_null() {
                return Ok(MmapInner {
                    base: at.cast::<u8>(),
                    mapped,
                    offset: within,
                    len,
                });
            }
        }
        // ファイルが直接セクション化できない場合は私的頁へ読み込み、読み取り専用化する。
        let mut inner = MmapInner::copy(len, file, offset)?;
        inner.make_read_only()?;
        Ok(inner)
    }

    /// 名の無い 0 の頁（書ける）。
    fn fresh(len: usize) -> io::Result<MmapInner> {
        if len == 0 {
            return Ok(MmapInner::empty());
        }
        let page = page_bytes();
        let mapped = pages(len, page)?;
        let mut at: *mut c_void = ptr::null_mut();
        check(unsafe {
            libc::n_memory_reserve(
                0,
                mapped as u64,
                0,
                0,
                libc::N_MEMORY_READ | libc::N_MEMORY_WRITE,
                0,
                &mut at,
            )
        })?;
        Ok(MmapInner {
            base: at.cast::<u8>(),
            mapped,
            offset: 0,
            len,
        })
    }

    /// ファイルの [offset, offset + len) を読んだ私的な頁（書ける。終わりの先は 0）。
    fn copy(len: usize, file: RawHandle, offset: u64) -> io::Result<MmapInner> {
        let inner = MmapInner::fresh(len)?;
        let mut done = 0usize;
        while done < len {
            let at = offset
                .checked_add(done as u64)
                .ok_or_else(|| io::Error::from(io::ErrorKind::InvalidInput))?;
            let dst = unsafe { inner.base.add(done) };
            let sqe = libc::n_io_sqe {
                op: libc::N_STORE_READ,
                handle: file,
                key: 0,
                flags: 0,
                args: [at, dst as u64, (len - done) as u64, 0],
            };
            let got = check(unsafe { libc::n_io_call(&sqe, ptr::null_mut()) })? as usize;
            if got == 0 {
                break;
            }
            done += got;
        }
        Ok(inner)
    }

    pub fn map(len: usize, file: RawHandle, offset: u64, _populate: bool, _no_reserve: bool) -> io::Result<MmapInner> {
        MmapInner::document(len, file, offset)
    }

    pub fn map_exec(len: usize, file: RawHandle, offset: u64, _populate: bool, _no_reserve: bool) -> io::Result<MmapInner> {
        let mut inner = MmapInner::copy(len, file, offset)?;
        inner.make_exec()?;
        Ok(inner)
    }

    pub fn map_mut(_: usize, _: RawHandle, _: u64, _: bool, _: bool) -> io::Result<MmapInner> {
        Err(io::Error::new(
            io::ErrorKind::Unsupported,
            "Nocturne のファイルへの共有書き込み写像は無い",
        ))
    }

    pub fn map_copy(len: usize, file: RawHandle, offset: u64, _populate: bool, _no_reserve: bool) -> io::Result<MmapInner> {
        MmapInner::copy(len, file, offset)
    }

    pub fn map_copy_read_only(
        len: usize,
        file: RawHandle,
        offset: u64,
        _populate: bool,
        _no_reserve: bool,
    ) -> io::Result<MmapInner> {
        MmapInner::document(len, file, offset)
    }

    pub fn map_anon(len: usize, _stack: bool, _populate: bool, _huge: Option<u8>, _no_reserve: bool) -> io::Result<MmapInner> {
        MmapInner::fresh(len)
    }

    pub fn flush(&self, _: usize, _: usize) -> io::Result<()> {
        Ok(())
    }

    pub fn flush_async(&self, _: usize, _: usize) -> io::Result<()> {
        Ok(())
    }

    fn protect(&mut self, access: u64) -> io::Result<()> {
        if self.mapped == 0 {
            return Ok(());
        }
        check(unsafe { libc::n_memory_protect(0, self.base.cast::<c_void>(), self.mapped as u64, access) })
            .map(|_| ())
    }

    pub fn make_read_only(&mut self) -> io::Result<()> {
        self.protect(libc::N_MEMORY_READ)
    }

    pub fn make_exec(&mut self) -> io::Result<()> {
        Err(unsupported_exec())
    }

    pub fn make_mut(&mut self) -> io::Result<()> {
        self.protect(libc::N_MEMORY_READ | libc::N_MEMORY_WRITE)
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
            unsafe { libc::n_memory_release(0, self.base.cast::<c_void>(), self.mapped as u64) };
        }
    }
}

unsafe impl Sync for MmapInner {}
unsafe impl Send for MmapInner {}

pub fn file_len(file: RawHandle) -> io::Result<u64> {
    let mut words = [0u64; 128];
    let frame = words.as_mut_ptr().cast::<libc::n_frame>();
    let bytes = (words.len() * size_of::<u64>()) as u64;
    let q = libc::n_text {
        utf8_ptr: libc::N_STORE_QUERY_INFO.as_ptr(),
        byte_len: (libc::N_STORE_QUERY_INFO.len() - 1) as u64,
    };
    check(unsafe { libc::n_handle_query(file, q, frame, bytes) })?;
    unsafe {
        if !libc::n_frame_fits(frame, bytes)
            || !libc::n_frame_is(frame, libc::N_STORE_INFO_SCHEMA)
            || (*frame).payload_bytes < size_of::<libc::n_store_info>() as u64
        {
            return Err(io::Error::from(io::ErrorKind::InvalidData));
        }
        let info = &*libc::n_frame_payload(frame).cast::<libc::n_store_info>();
        Ok(info.size)
    }
}
