//! Nocturne の一時ファイル（現行 64 bit 型付きストア `core/store.h`）。
//! 項目に UNIX の mode も読むだけの印もリンクも無い。開いているファイルは名を消しても、閉じるまでハンドルで読み書きできる。

use core::mem::size_of;
use core::ptr;
use std::ffi::OsStr;
use std::fs::{File, OpenOptions};
use std::io;
use std::os::nocturne::ffi::OsStrExt;
use std::os::nocturne::fs::MetadataExt;
use std::path::Path;

use crate::util;

fn not_supported<T>(msg: &str) -> io::Result<T> {
    Err(io::Error::new(io::ErrorKind::Unsupported, msg))
}

fn n_text(bytes: &[u8]) -> libc::n_text {
    libc::n_text {
        utf8_ptr: bytes.as_ptr(),
        byte_len: bytes.len() as u64,
    }
}

struct OwnedStoreHandle(libc::n_handle);

impl Drop for OwnedStoreHandle {
    fn drop(&mut self) {
        if self.0 != 0 {
            unsafe { libc::n_handle_close(self.0) };
        }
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
    if unsafe { libc::n_handle_query(h, q, frame, bytes) } < 0 {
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

fn normalize(raw: &[u8]) -> Vec<u8> {
    raw.iter().map(|&b| if b == b'/' { b'\\' } else { b }).collect()
}

fn path_below(base: &[u8], full: &[u8]) -> Option<usize> {
    let mut b = base;
    while b.len() > 3 && b.ends_with(b"\\") {
        b = &b[..b.len() - 1];
    }
    if b.len() == 3 && b[1] == b':' && b[2] == b'\\' {
        if full.len() >= 3 && full[0].eq_ignore_ascii_case(&b[0]) && full[1] == b':' && full[2] == b'\\' {
            return Some(3);
        }
        return None;
    }
    if full.len() < b.len() || !full[..b.len()].eq_ignore_ascii_case(b) {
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

fn open_parent_for_write(path: &Path) -> io::Result<(OwnedStoreHandle, Vec<u8>)> {
    let abs = std::path::absolute(path)?;
    let full = normalize(abs.as_os_str().as_bytes());
    let Some(sep) = full.iter().rposition(|&b| b == b'\\') else {
        return Err(io::Error::from(io::ErrorKind::InvalidInput));
    };
    let name = full[sep + 1..].to_vec();
    if name.is_empty() {
        return Err(io::Error::from(io::ErrorKind::InvalidInput));
    }
    let parent_path = if sep == 2 && full[1] == b':' {
        &full[..3]
    } else {
        &full[..sep]
    };

    let sf = unsafe { libc::n_process_startup() };
    if sf.is_null() {
        return Err(io::Error::from(io::ErrorKind::NotFound));
    }
    let sf = unsafe { &*sf };
    let fixed = [sf.program, sf.system];
    let total = 2 + sf.handle_count as usize;
    let mut base: libc::n_handle = 0;
    let mut best_len = 0usize;
    let mut rest: &[u8] = &[];
    for k in 0..total {
        let h = if k < 2 {
            fixed[k]
        } else if !sf.handles.is_null() {
            unsafe { *sf.handles.add(k - 2) }
        } else {
            0
        };
        let Some(hp) = query_handle_path(h) else { continue };
        let hp = normalize(&hp);
        if let Some(at) = path_below(&hp, parent_path) {
            if base == 0 || hp.len() > best_len {
                base = h;
                best_len = hp.len();
                rest = &parent_path[at..];
            }
        }
    }
    if base == 0 {
        return Err(io::Error::from(io::ErrorKind::NotFound));
    }
    let parts: Vec<&[u8]> = rest.split(|&b| b == b'\\').filter(|s| !s.is_empty()).collect();
    if parts.is_empty() {
        let mut dup: libc::n_handle = 0;
        let r = unsafe { libc::n_handle_duplicate(base, libc::N_STORE_ACCESS_WRITE, &mut dup) };
        if r < 0 {
            return Err(io::Error::from_raw_os_error((-r) as i32));
        }
        return Ok((OwnedStoreHandle(dup), name));
    }
    let mut cur = base;
    let mut owned = false;
    for (i, part) in parts.iter().enumerate() {
        let is_last = i + 1 == parts.len();
        let access = if is_last {
            libc::N_STORE_ACCESS_WRITE
        } else {
            libc::N_STORE_ACCESS_ENTER
        };
        let mut next: libc::n_handle = 0;
        let r = unsafe { libc::n_handle_open(cur, n_text(part), access, ptr::null(), &mut next) };
        if owned {
            unsafe { libc::n_handle_close(cur) };
        }
        if r < 0 {
            return Err(io::Error::from_raw_os_error((-r) as i32));
        }
        cur = next;
        owned = true;
    }
    Ok((OwnedStoreHandle(cur), name))
}

pub fn create_named(
    path: &Path,
    open_options: &mut OpenOptions,
    permissions: Option<&std::fs::Permissions>,
) -> io::Result<File> {
    if permissions.map_or(false, |p| p.readonly()) {
        return not_supported("Nocturne のファイルに読むだけの印は無い");
    }
    open_options.create_new(true).read(true).write(true).open(path)
}

/// 名の無い一時のファイル：作ってすぐ名を消す。最後のハンドルを閉じると中身も消える。
pub fn create(dir: &Path) -> io::Result<File> {
    util::create_helper(
        dir,
        OsStr::new(".tmp"),
        OsStr::new(""),
        crate::NUM_RAND_CHARS,
        |path| {
            let file = OpenOptions::new()
                .create_new(true)
                .read(true)
                .write(true)
                .open(&path)?;
            std::fs::remove_file(&path)?;
            Ok(file)
        },
    )
}

/// 同じファイルの二つ目のハンドル。名が別の項目に替わっていれば断る（ノード ID で比べる）。
pub fn reopen(file: &File, path: &Path) -> io::Result<File> {
    let new_file = OpenOptions::new().read(true).write(true).open(path)?;
    if file.metadata()?.id() != new_file.metadata()?.id() {
        return Err(io::Error::new(
            io::ErrorKind::NotFound,
            "original tempfile has been replaced",
        ));
    }
    Ok(new_file)
}

pub fn keep(_: &Path) -> io::Result<()> {
    Ok(())
}

/// overwrite なら `std::fs::rename`（`N_STORE_REPLACE`）。そうでなければ `N_STORE_MOVE`（既存があれば失敗）。
pub fn persist(old_path: &Path, new_path: &Path, overwrite: bool) -> io::Result<()> {
    if overwrite {
        return std::fs::rename(old_path, new_path);
    }
    let (old_parent, old_name) = open_parent_for_write(old_path)?;
    let (new_parent, new_name) = open_parent_for_write(new_path)?;
    let mut arg = libc::n_store_move {
        name: n_text(&old_name),
        to: new_parent.0,
        to_name: n_text(&new_name),
    };
    let r = unsafe {
        libc::n_handle_call(
            old_parent.0,
            libc::N_STORE_MOVE,
            (&raw mut arg).cast(),
            size_of::<libc::n_store_move>() as u64,
        )
    };
    if r < 0 {
        Err(io::Error::from_raw_os_error((-r) as i32))
    } else {
        Ok(())
    }
}
