//! Nocturne：動いているプログラムは自分の文書を READ の開きで読み続ける（kernel/src/mm/program.c）。名前を消しても、
//! ほかの文書がその名前を取っても、動いているプロセスは開いた時の中身を走り続ける。

use std::env;
use std::fs;
use std::io;
use std::path::Path;

pub fn self_delete(exe: &Path) -> Result<(), io::Error> {
    fs::remove_file(exe)
}

/// 新しい中身を同じフォルダーの一時の文書へ写し、名前を一つの確定で取らせる（`fs::rename` は `n_entry_replace`）。
pub fn self_replace(new_executable: &Path) -> Result<(), io::Error> {
    let exe = env::current_exe()?;
    let prefix = match exe.file_stem().and_then(|x| x.to_str()) {
        Some(hint) => format!(".{hint}.__temp__"),
        None => ".__temp__".into(),
    };
    let folder = exe
        .parent()
        .ok_or_else(|| io::Error::new(io::ErrorKind::Other, "executable has no known parent folder"))?;
    let tmp = tempfile::Builder::new().prefix(&prefix).tempfile_in(folder)?;
    fs::copy(new_executable, tmp.path())?;
    let (_, path) = tmp.keep()?;
    fs::rename(&path, &exe).inspect_err(|_| {
        fs::remove_file(&path).ok();
    })
}
