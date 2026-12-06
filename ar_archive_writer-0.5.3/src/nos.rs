//! NOS にはアーカイブ形式が無い（Nocturne の `docs/nos.md` の 2 章・5.5 章）。
//! 複数の `.NOBJ` をまとめる時は `nos-link --kind=object` の部分リンクを使う。

use std::io::{self, Seek, Write};

use crate::NewArchiveMember;

pub(crate) fn write_nos_archive<W: Write + Seek>(
    _w: &mut W,
    _members: &[NewArchiveMember<'_>],
) -> io::Result<()> {
    Err(io::Error::new(
        io::ErrorKind::InvalidInput,
        "NOS にアーカイブ形式は無い（nos-link --kind=object で .NOBJ にまとめる）",
    ))
}
