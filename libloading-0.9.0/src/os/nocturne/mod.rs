//! Nocturne のライブラリーの読み込み（現行 64 bit ネイティブ ABI：`core/image.h`）。
//!
//! ライブラリーは `.NLIB` イメージで、`core.NLIB` の `n_library_load` が読み込み、シンボルは
//! `n_image_symbol` で引く。読み込んだイメージはプロセスの終わりまで外れないので、[`Library`] を
//! 落としても [`Library::close`] を呼んでも何も外れない。

use crate::as_filename::AsFilename;
use crate::as_symbol_name::AsSymbolName;
use crate::util::ensure_compatible_types;
use alloc::ffi::CString;
use alloc::format;
use alloc::string::String;
use alloc::vec;
use alloc::vec::Vec;
use core::ffi::{c_char, c_void, CStr};
use core::mem::size_of;
use core::{fmt, marker, ptr};

/// 読み込んだライブラリー（プラットフォームの側。[`crate::Library`] の中身）。
pub struct Library {
    image: *const libc::n_image,
}

// イメージはプロセスの終わりまで動かず変わらず、n_image_symbol はどのスレッドからも呼べる。
unsafe impl Send for Library {}
unsafe impl Sync for Library {}

impl Library {
    /// `filename` の `.NLIB` を読み込み、構築子を走らせる。
    ///
    /// # Safety
    ///
    /// 読み込みはライブラリーの構築子を走らせる。中身の分からない外の関数を呼ぶのと同じ条件が要る。
    pub unsafe fn new(filename: impl AsFilename) -> Result<Library, crate::Error> {
        filename.nocturne_filename(|path| unsafe { load_path(path) })
    }

    /// 既に `N_STORE_ACCESS_LOAD` 付きで開かれているファイルハンドル `file` から `.NLIB` を読み込む。
    ///
    /// # Safety
    ///
    /// `file` は有効なファイルハンドルであり、[`Library::new`] と同じ安全条件を満たすこと。
    pub unsafe fn from_file_handle(file: libc::n_handle) -> Result<Library, crate::Error> {
        unsafe { load_handle(file, "<handle>") }
    }

    /// シンボル `symbol` の番地を引く。
    ///
    /// # Safety
    ///
    /// `T` はシンボルの本当の型でなければならない。
    pub unsafe fn get<T>(&self, symbol: impl AsSymbolName) -> Result<Symbol<T>, crate::Error> {
        ensure_compatible_types::<T, *mut c_void>()?;
        symbol.symbol_name(|name| {
            let wanted = unsafe { CStr::from_ptr(name) }.to_bytes();
            let text_name = libc::n_text {
                utf8_ptr: wanted.as_ptr(),
                byte_len: wanted.len() as u64,
            };
            let mut address: *mut c_void = ptr::null_mut();
            let r = unsafe { libc::n_image_symbol(self.image, text_name, ptr::null(), 0, &mut address) };
            if r < 0 || address.is_null() {
                let sym = String::from_utf8_lossy(wanted);
                let message = format!("エクスポート {} が引けない：{}", sym, result_text(r));
                return Err(crate::Error::ImageSymbol {
                    source: crate::error::NocturneError(text(message)),
                });
            }
            Ok(Symbol {
                pointer: address,
                pd: marker::PhantomData,
            })
        })
    }

    /// 何もしない：イメージはプロセスの終わりまで外れない。
    pub fn close(self) -> Result<(), crate::Error> {
        Ok(())
    }
}

impl fmt::Debug for Library {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_fmt(format_args!("Library@{:p}", self.image))
    }
}

fn n_text(bytes: &[u8]) -> libc::n_text {
    libc::n_text {
        utf8_ptr: bytes.as_ptr(),
        byte_len: bytes.len() as u64,
    }
}

fn query_handle_path(h: libc::n_handle) -> Option<Vec<u8>> {
    if h == 0 {
        return None;
    }
    let mut words = vec![0u64; 512];
    let frame = words.as_mut_ptr().cast::<libc::n_frame>();
    let bytes = (words.len() * size_of::<u64>()) as u64;
    let q = n_text(&libc::N_STORE_QUERY_PATH[..libc::N_STORE_QUERY_PATH.len() - 1]);
    let r = unsafe { libc::n_handle_query(h, q, frame, bytes) };
    if r < 0 {
        return None;
    }
    unsafe {
        if !libc::n_frame_fits(frame, bytes)
            || !libc::n_frame_is(frame, libc::N_STORE_PATH_SCHEMA)
            || (*frame).payload_bytes < size_of::<libc::n_store_path>() as u64
        {
            return None;
        }
        let sp = &*libc::n_frame_payload(frame).cast::<libc::n_store_path>();
        if !libc::n_frame_slice_fits(frame, sp.path, 1) {
            return None;
        }
        let t = libc::n_frame_text(frame, sp.path);
        if t.utf8_ptr.is_null() {
            return None;
        }
        Some(core::slice::from_raw_parts(t.utf8_ptr, t.byte_len as usize).to_vec())
    }
}

fn normalize_path(raw: &[u8]) -> Vec<u8> {
    let mut norm = Vec::with_capacity(raw.len());
    for &b in raw {
        norm.push(if b == b'/' { b'\\' } else { b });
    }
    let mut prefix: Vec<u8> = Vec::new();
    let mut pos = 0usize;
    if norm.len() >= 3
        && norm[0].is_ascii_alphabetic()
        && norm[1] == b':'
        && norm[2] == b'\\'
    {
        prefix.extend_from_slice(&norm[..3]);
        pos = 3;
    }
    let mut segs: Vec<&[u8]> = Vec::new();
    while pos < norm.len() {
        while pos < norm.len() && norm[pos] == b'\\' {
            pos += 1;
        }
        if pos >= norm.len() {
            break;
        }
        let start = pos;
        while pos < norm.len() && norm[pos] != b'\\' {
            pos += 1;
        }
        let seg = &norm[start..pos];
        if seg == b"." {
            continue;
        }
        if seg == b".." {
            if let Some(&last) = segs.last() {
                if last != b".." {
                    segs.pop();
                    continue;
                }
            }
            if prefix.is_empty() {
                segs.push(seg);
            }
            continue;
        }
        segs.push(seg);
    }
    let mut out = prefix;
    for (i, seg) in segs.iter().enumerate() {
        if i > 0 {
            out.push(b'\\');
        }
        out.extend_from_slice(seg);
    }
    out
}

fn path_below(base: &[u8], full: &[u8]) -> Option<usize> {
    let mut b = base;
    while b.len() > 3 && b.ends_with(b"\\") {
        b = &b[..b.len() - 1];
    }
    if b.len() == 3 && b[1] == b':' && b[2] == b'\\' {
        if full.len() >= 3
            && full[0].eq_ignore_ascii_case(&b[0])
            && full[1] == b':'
            && full[2] == b'\\'
        {
            return Some(3);
        }
        return None;
    }
    if full.len() < b.len() {
        return None;
    }
    if !full[..b.len()].eq_ignore_ascii_case(b) {
        return None;
    }
    if full.len() == b.len() {
        Some(full.len())
    } else if full[b.len()] == b'\\' {
        Some(b.len() + 1)
    } else {
        None
    }
}

fn open_for_load(raw_path: &[u8]) -> Result<libc::n_handle, libc::n_result> {
    let mut full = normalize_path(raw_path);
    let is_abs = full.len() >= 3 && full[0].is_ascii_alphabetic() && full[1] == b':' && full[2] == b'\\';
    #[cfg(feature = "std")]
    if !is_abs {
        if let Ok(cwd) = std::env::current_dir() {
            use std::os::nocturne::ffi::OsStrExt;
            let mut combined = cwd.as_os_str().as_bytes().to_vec();
            if !combined.ends_with(b"\\") && !combined.ends_with(b"/") {
                combined.push(b'\\');
            }
            combined.extend_from_slice(&full);
            full = normalize_path(&combined);
        }
    }

    let sf = unsafe { libc::n_process_startup() };
    if sf.is_null() {
        return Err(-(libc::N_ERR_NOT_FOUND as libc::n_result));
    }
    let sf = unsafe { &*sf };

    let mut base: libc::n_handle = 0;
    let mut rest: &[u8] = &full;
    let is_full_now = full.len() >= 3 && full[0].is_ascii_alphabetic() && full[1] == b':' && full[2] == b'\\';
    if !is_full_now {
        if sf.program == 0 {
            return Err(-(libc::N_ERR_NOT_FOUND as libc::n_result));
        }
        base = sf.program;
        while rest.starts_with(b"\\") {
            rest = &rest[1..];
        }
    } else {
        let mut best_len = 0usize;
        let fixed = [sf.program, sf.system];
        let total = 2 + sf.handle_count as usize;
        for k in 0..total {
            let h = if k < 2 {
                fixed[k]
            } else if !sf.handles.is_null() {
                unsafe { *sf.handles.add(k - 2) }
            } else {
                0
            };
            let Some(hpath) = query_handle_path(h) else { continue };
            let hpath = normalize_path(&hpath);
            if let Some(at) = path_below(&hpath, &full) {
                if base == 0 || hpath.len() > best_len {
                    base = h;
                    best_len = hpath.len();
                    rest = &full[at..];
                }
            }
        }
        if base == 0 {
            return Err(-(libc::N_ERR_NOT_FOUND as libc::n_result));
        }
    }

    let mut cur = base;
    let mut owned = false;
    let parts: Vec<&[u8]> = rest.split(|&b| b == b'\\').filter(|s| !s.is_empty()).collect();
    if parts.is_empty() {
        return Err(-(libc::N_ERR_INVALID as libc::n_result));
    }
    for (i, part) in parts.iter().enumerate() {
        let is_last = i + 1 == parts.len();
        let access = if is_last {
            libc::N_STORE_ACCESS_READ | libc::N_STORE_ACCESS_LOAD
        } else {
            libc::N_STORE_ACCESS_ENTER
        };
        let mut next: libc::n_handle = 0;
        let r = unsafe { libc::n_handle_open(cur, n_text(part), access, ptr::null(), &mut next) };
        if owned {
            unsafe { libc::n_handle_close(cur) };
        }
        if r < 0 {
            return Err(r);
        }
        cur = next;
        owned = true;
    }
    Ok(cur)
}

unsafe fn load_path(path: *const c_char) -> Result<Library, crate::Error> {
    let raw = unsafe { CStr::from_ptr(path) }.to_bytes();
    let shown = String::from_utf8_lossy(raw);
    let file = open_for_load(raw).map_err(|r| crate::Error::ImageLoad {
        source: crate::error::NocturneError(text(format!("{shown}：{}", result_text(r)))),
    })?;
    let res = unsafe { load_handle(file, &shown) };
    unsafe { libc::n_handle_close(file) };
    res
}

unsafe fn load_handle(file: libc::n_handle, shown: &str) -> Result<Library, crate::Error> {
    let mut fail_words = [0u64; 128];
    let fail_frame = fail_words.as_mut_ptr().cast::<libc::n_frame>();
    let fail_bytes = (fail_words.len() * size_of::<u64>()) as u64;
    let mut image: *const libc::n_image = ptr::null();
    let r = unsafe { libc::n_library_load(0, file, fail_frame, fail_bytes, &mut image) };
    if r < 0 || image.is_null() {
        let detail = format_link_failure(fail_frame, fail_bytes, r);
        return Err(crate::Error::ImageLoad {
            source: crate::error::NocturneError(text(format!("{shown}：{detail}"))),
        });
    }
    Ok(Library { image })
}

fn slice_to_string(frame: *const libc::n_frame, slice: libc::n_frame_slice) -> String {
    if slice.count == 0 {
        return String::new();
    }
    unsafe {
        if !libc::n_frame_slice_fits(frame, slice, 1) {
            return String::new();
        }
        let t = libc::n_frame_text(frame, slice);
        if t.utf8_ptr.is_null() || t.byte_len == 0 {
            return String::new();
        }
        String::from_utf8_lossy(core::slice::from_raw_parts(t.utf8_ptr, t.byte_len as usize)).into_owned()
    }
}

fn format_link_failure(frame: *const libc::n_frame, bytes: u64, r: libc::n_result) -> String {
    unsafe {
        if libc::n_frame_fits(frame, bytes)
            && libc::n_frame_is(frame, libc::N_LINK_FAILURE_SCHEMA)
            && (*frame).payload_bytes >= size_of::<libc::n_link_failure>() as u64
        {
            let f = &*libc::n_frame_payload(frame).cast::<libc::n_link_failure>();
            let lib = slice_to_string(frame, f.library);
            let sym = slice_to_string(frame, f.symbol);
            if !lib.is_empty() || !sym.is_empty() {
                return format!("結び付け失敗 (reason={}, library={}, symbol={})", f.reason, lib, sym);
            }
        }
    }
    result_text(r)
}

fn result_text(r: libc::n_result) -> String {
    let mut buf = [0u8; 256];
    let n = unsafe { libc::n_result_text(r, buf.as_mut_ptr(), buf.len() as u64) };
    if n <= 0 {
        return format!("error {}", -r);
    }
    let len = (n as usize).min(buf.len());
    String::from_utf8_lossy(&buf[..len]).into_owned()
}

fn text(message: String) -> CString {
    CString::new(message).unwrap_or_default()
}

/// ライブラリーのシンボル（プラットフォームの側。[`crate::Symbol`] の中身）。
pub struct Symbol<T> {
    pointer: *mut c_void,
    pd: marker::PhantomData<T>,
}

impl<T> Symbol<T> {
    /// シンボルの番地。
    pub fn into_raw(self) -> *mut c_void {
        self.pointer
    }

    /// シンボルの番地。
    pub fn as_raw_ptr(self) -> *mut c_void {
        self.pointer
    }
}

impl<T> Symbol<Option<T>> {
    /// 番地が null でなければ `Some`。
    pub fn lift_option(self) -> Option<Symbol<T>> {
        if self.pointer.is_null() {
            None
        } else {
            Some(Symbol {
                pointer: self.pointer,
                pd: marker::PhantomData,
            })
        }
    }
}

unsafe impl<T: Send> Send for Symbol<T> {}
unsafe impl<T: Sync> Sync for Symbol<T> {}

impl<T> Clone for Symbol<T> {
    fn clone(&self) -> Symbol<T> {
        Symbol { ..*self }
    }
}

impl<T> core::ops::Deref for Symbol<T> {
    type Target = T;
    fn deref(&self) -> &T {
        unsafe { &*(&self.pointer as *const *mut _ as *const T) }
    }
}

impl<T> fmt::Debug for Symbol<T> {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_fmt(format_args!("Symbol@{:p}", self.pointer))
    }
}
