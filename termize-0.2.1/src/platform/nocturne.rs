//! Nocturne：端末の升目の大きさは端末に問う（中核のライブラリーの `n_terminal_size`）。端末へつながらない
//! ハンドルは `None`。

type Stream = unsafe extern "C" fn(*mut libc::n_handle) -> libc::n_result;

/// 標準の流れ（`n_input`・`n_output`・`n_log`）がつながる端末の（列、行）。
fn size_of(stream: Stream) -> Option<(usize, usize)> {
    let mut h = libc::n_handle { handle: -1 };
    if unsafe { stream(&mut h) } < 0 {
        return None;
    }
    let mut size = libc::n_terminal_grid { columns: 0, rows: 0 };
    if unsafe { libc::n_terminal_size(h, &mut size) } < 0 || size.columns == 0 || size.rows == 0 {
        return None;
    }
    Some((size.columns as usize, size.rows as usize))
}

/// Query the current processes's output (`stdout`), input (`stdin`), and error (`stderr`) in
/// that order, in the attempt to determine terminal width.
pub fn dimensions() -> Option<(usize, usize)> {
    dimensions_stdout().or_else(dimensions_stdin).or_else(dimensions_stderr)
}

/// Query the current processes's output (`stdout`) *only*, in the attempt to determine terminal
/// width.
pub fn dimensions_stdout() -> Option<(usize, usize)> {
    size_of(libc::n_output)
}

/// Query the current processes's input (`stdin`) *only*, in the attempt to determine terminal
/// width.
pub fn dimensions_stdin() -> Option<(usize, usize)> {
    size_of(libc::n_input)
}

/// Query the current processes's error output (`stderr`) *only*, in the attempt to determine
/// terminal width.
pub fn dimensions_stderr() -> Option<(usize, usize)> {
    size_of(libc::n_log)
}
