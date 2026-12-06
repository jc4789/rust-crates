//! Nocturne は非テレタイプであり、文字セルの端末格子を持たない。

/// Query the current process's output (`stdout`), input (`stdin`), and error (`stderr`) in
/// that order, in the attempt to determine terminal width.
pub fn dimensions() -> Option<(usize, usize)> {
    None
}

/// Query the current process's output (`stdout`) *only*, in the attempt to determine terminal
/// width.
pub fn dimensions_stdout() -> Option<(usize, usize)> {
    None
}

/// Query the current process's input (`stdin`) *only*, in the attempt to determine terminal
/// width.
pub fn dimensions_stdin() -> Option<(usize, usize)> {
    None
}

/// Query the current process's error output (`stderr`) *only*, in the attempt to determine
/// terminal width.
pub fn dimensions_stderr() -> Option<(usize, usize)> {
    None
}
