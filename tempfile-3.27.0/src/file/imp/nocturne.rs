//! Nocturne の一時の文書（docs/nocturne-native-abi.md §3）。項目に UNIX の mode も読むだけの印も無く、
//! リンクも無い。開いている文書は名を消しても、閉じるまでハンドルで読み書きできる。

use std::ffi::{CString, OsStr};
use std::fs::{File, OpenOptions};
use std::io;
use std::os::nocturne::ffi::OsStrExt;
use std::os::nocturne::fs::MetadataExt;
use std::path::Path;

use crate::util;

fn not_supported<T>(msg: &str) -> io::Result<T> {
    Err(io::Error::new(io::ErrorKind::Unsupported, msg))
}

pub fn create_named(
    path: &Path,
    open_options: &mut OpenOptions,
    permissions: Option<&std::fs::Permissions>,
) -> io::Result<File> {
    if permissions.map_or(false, |p| p.readonly()) {
        return not_supported("Nocturne の文書に読むだけの印は無い");
    }
    open_options.create_new(true).read(true).write(true).open(path)
}

/// 名の無い一時の文書：作ってすぐ名を消す。最後のハンドルを閉じると中身も消える。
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

/// 同じ文書の二つ目のハンドル。名が別の項目に替わっていれば断る（項目の番号で比べる）。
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

/// overwrite なら名にある文書を同じ保存で置き換える（`std::fs::rename`、`n_entry_replace`）。そうでなければ
/// 名がもうあると断る（`n_entry_move`）。上書きしない移しは std の安定した口に無いので、C ライブラリーを呼ぶ。
pub fn persist(old_path: &Path, new_path: &Path, overwrite: bool) -> io::Result<()> {
    if overwrite {
        return std::fs::rename(old_path, new_path);
    }
    let from = complete_path(old_path)?;
    let to = complete_path(new_path)?;
    // SAFETY: 二つとも NUL で終わる完全なパス。
    let r = unsafe { libc::n_entry_move(from.as_ptr(), to.as_ptr()) };
    if r < 0 {
        Err(io::Error::from_raw_os_error((-r) as i32))
    } else {
        Ok(())
    }
}

fn complete_path(path: &Path) -> io::Result<CString> {
    let full = std::path::absolute(path)?;
    CString::new(full.as_os_str().as_bytes())
        .map_err(|_| io::Error::new(io::ErrorKind::InvalidInput, "path contains a nul byte"))
}
