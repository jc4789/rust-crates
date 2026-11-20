//! .NOS のアーカイブの書き（Nocturne の `docs/nos.md` の 9 章。形は `object::nos`）。
//!
//! メンバーは、.NOS のオブジェクト（`NOS_MEMBER_OBJECT`）か、リンカーが読まないツール用のデータ（`NOS_MEMBER_DATA`。
//! rustc の `lib.rmeta`、rlib に束ねた C のアーカイブなど）。索引 SYMBOLS は、オブジェクトの GLOBAL と WEAK の定義を名前の byte の昇順に並べ、同じ名前は前のメンバー
//! を指す。スライスの中は、ヘッダー、テーブルの一覧、STRINGS、MEMBERS、SYMBOLS、8 に揃えたメンバーの中身の順。

use std::io::{self, Seek, Write};
use std::mem::size_of;

use object::pod::bytes_of;
use object::{LittleEndian as LE, U32, U64, nos};

use crate::NewArchiveMember;

fn invalid(message: String) -> io::Error {
    io::Error::new(io::ErrorKind::InvalidInput, message)
}

fn align_to(buffer: &mut Vec<u8>, align: usize) -> usize {
    let at = buffer.len().next_multiple_of(align);
    buffer.resize(at, 0);
    at
}

/// 文字列のテーブル（位置 0 は空の名前）に name を足し、位置を返す。
fn add_string(strings: &mut Vec<u8>, name: &[u8]) -> io::Result<u32> {
    if name.contains(&0) {
        return Err(invalid(format!(
            "アーカイブの名前 {:?} が NUL を含む",
            String::from_utf8_lossy(name)
        )));
    }
    let at = u32::try_from(strings.len())
        .map_err(|_| invalid("アーカイブの文字列のテーブルが大きすぎる".into()))?;
    strings.extend_from_slice(name);
    strings.push(0);
    Ok(at)
}

fn table(kind: u32, flags: u32, entry_bytes: usize, offset: usize, bytes: usize) -> nos::Table {
    nos::Table {
        kind: U32::new(LE, kind),
        flags: U32::new(LE, flags),
        entry_bytes: U32::new(LE, entry_bytes as u32),
        reserved: U32::new(LE, 0),
        offset: U64::new(LE, offset as u64),
        bytes: U64::new(LE, bytes as u64),
    }
}

pub(crate) fn write_nos_archive<W: Write + Seek>(
    w: &mut W,
    members: &[NewArchiveMember<'_>],
) -> io::Result<()> {
    let mut strings = vec![0u8];
    let mut entries = Vec::with_capacity(members.len());
    let mut symbols: Vec<(Vec<u8>, u32)> = Vec::new();
    let mut contents = Vec::new();
    for (index, member) in members.iter().enumerate() {
        let data = (*member.buf).as_ref();
        let number =
            u32::try_from(index).map_err(|_| invalid("アーカイブのメンバーが多すぎる".into()))?;
        let kind = match nos::file_kind(data) {
            Some(nos::NOS_KIND_OBJECT) => nos::NOS_MEMBER_OBJECT,
            _ => nos::NOS_MEMBER_DATA,
        };
        if kind == nos::NOS_MEMBER_OBJECT {
            let readable = (member.object_reader.get_symbols)(data, &mut |name| {
                symbols.push((name.to_vec(), number));
                Ok(())
            })?;
            if !readable {
                return Err(invalid(format!(
                    "{} は読める .NOS のオブジェクトでない",
                    member.member_name
                )));
            }
        }
        let at = align_to(&mut contents, 8);
        contents.extend_from_slice(data);
        entries.push(nos::Member {
            name: U32::new(LE, add_string(&mut strings, member.member_name.as_bytes())?),
            kind: U32::new(LE, kind),
            offset: U64::new(LE, at as u64),
            bytes: U64::new(LE, data.len() as u64),
        });
    }
    symbols.sort();
    symbols.dedup_by(|later, earlier| later.0 == earlier.0);
    let mut index = Vec::with_capacity(symbols.len() * size_of::<nos::ArchiveSymbol>());
    for (name, member) in &symbols {
        let symbol = nos::ArchiveSymbol {
            name: U32::new(LE, add_string(&mut strings, name)?),
            member: U32::new(LE, *member),
        };
        index.extend_from_slice(bytes_of(&symbol));
    }

    let mut slice = vec![0u8; size_of::<nos::ArchiveHeader>()];
    let list = align_to(&mut slice, 8);
    slice.resize(list + 3 * size_of::<nos::Table>(), 0);
    let strings_at = align_to(&mut slice, 8);
    slice.extend_from_slice(&strings);
    let members_at = align_to(&mut slice, 8);
    slice.resize(members_at + entries.len() * size_of::<nos::Member>(), 0);
    let index_at = align_to(&mut slice, 8);
    slice.extend_from_slice(&index);
    let contents_at = align_to(&mut slice, 8);
    slice.extend_from_slice(&contents);
    for (i, member) in entries.iter_mut().enumerate() {
        member.offset = U64::new(LE, member.offset.get(LE) + contents_at as u64);
        let at = members_at + i * size_of::<nos::Member>();
        slice[at..at + size_of::<nos::Member>()].copy_from_slice(bytes_of(member));
    }
    let tables = [
        table(nos::NOS_ARCHIVE_STRINGS, 0, 0, strings_at, strings.len()),
        table(
            nos::NOS_ARCHIVE_MEMBERS,
            nos::NOS_TABLE_CRITICAL,
            size_of::<nos::Member>(),
            members_at,
            entries.len() * size_of::<nos::Member>(),
        ),
        table(
            nos::NOS_ARCHIVE_SYMBOLS,
            nos::NOS_TABLE_CRITICAL,
            size_of::<nos::ArchiveSymbol>(),
            index_at,
            index.len(),
        ),
    ];
    for (i, t) in tables.iter().enumerate() {
        let at = list + i * size_of::<nos::Table>();
        slice[at..at + size_of::<nos::Table>()].copy_from_slice(bytes_of(t));
    }
    let head = nos::ArchiveHeader {
        head_bytes: U32::new(LE, size_of::<nos::ArchiveHeader>() as u32),
        table_count: U32::new(LE, tables.len() as u32),
        table_bytes: U32::new(LE, size_of::<nos::Table>() as u32),
        reserved: U32::new(LE, 0),
        tables: U64::new(LE, list as u64),
    };
    slice[..size_of::<nos::ArchiveHeader>()].copy_from_slice(bytes_of(&head));
    w.write_all(&nos::write_container(nos::NOS_KIND_ARCHIVE, &slice))
}
