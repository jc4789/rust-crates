//! Nocturne：C: の項目は変えた時刻（壁時計の秒とナノ秒）を一つだけ持つ（Nocturne の
//! docs/nocturne-native-abi.md §3）。パスの時刻は std の `fs::set_times`（`n_entry_set_modified`：文書も
//! フォルダーも今変わる）、ハンドルの時刻は `File::set_times`（次の保存が記す）。読んだ時刻は使わない。
use crate::FileTime;
use std::fs;
use std::io;
use std::path::Path;

/// リンクは無い：項目そのものの時刻。
pub fn set_symlink_file_times(p: &Path, atime: FileTime, mtime: FileTime) -> io::Result<()> {
    super::set_file_times(p, atime, mtime)
}

pub fn from_last_modification_time(meta: &fs::Metadata) -> FileTime {
    FileTime::from_system_time(meta.modified().expect("Nocturne の項目は変えた時刻を持つ"))
}

/// 読んだ時刻は持たない：変えた時刻。
pub fn from_last_access_time(meta: &fs::Metadata) -> FileTime {
    from_last_modification_time(meta)
}

/// 作った時刻は持たない。
pub fn from_creation_time(_meta: &fs::Metadata) -> Option<FileTime> {
    None
}

pub fn set_times(path: &Path, times: fs::FileTimes) -> io::Result<()> {
    fs::set_times(path, times)
}
