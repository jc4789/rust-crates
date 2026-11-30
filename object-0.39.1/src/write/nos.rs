//! .NOS のオブジェクトの書き（形は [`crate::nos`]、規則は Nocturne の `docs/nos.md` の 8 章）。
//!
//! セクションの役割は、`SectionFlags::Nos` があればその役割、なければ種類から決める：Text は CODE、Data は DATA、
//! 読み取り専用のデータは CONSTANT（イメージのアドレスへのリロケーションを持てば、リンカーが RELOCATED に置く）、
//! UninitializedData は ZERO、Tls と UninitializedTls は TLS_DATA と TLS_ZERO、Debug は名前（`.debug_<部分>`）の
//! DWARF の部分の DEBUG、Other はツール用のデータ（BLOB。イメージの `BLOBS` になる）、Linker は宣言（DECLARATION）。
//! common のシンボルは .NOS に無い。リロケーションの addend はエントリーが持つ。

use alloc::vec::Vec;
use core::convert::TryFrom;

use crate::endian::{LittleEndian as LE, I64, U32, U64};
use crate::nos;
use crate::pod::bytes_of;
use crate::write::{
    Error, Object, RelocationInternal, Result, Section, SectionFlags, SectionKind, StandardSection,
    SymbolSection, WritableBuffer,
};
use crate::{
    ComdatKind, RelocationEncoding, RelocationFlags, RelocationKind, SymbolKind, SymbolScope,
};

/// 文字列のテーブル。位置 0 は空の名前。
struct Strings(Vec<u8>);

impl Strings {
    fn add(&mut self, name: &[u8]) -> Result<u32> {
        if name.is_empty() {
            return Ok(0);
        }
        if name.contains(&0) {
            return Err(Error(format!(".NOS の名前 {:?} が NUL を含む", name)));
        }
        let at = u32::try_from(self.0.len())
            .map_err(|_| Error(".NOS の文字列のテーブルが大きすぎる".into()))?;
        self.0.extend_from_slice(name);
        self.0.push(0);
        Ok(at)
    }
}

fn align_to(buffer: &mut Vec<u8>, align: usize) -> usize {
    let at = buffer.len().next_multiple_of(align);
    buffer.resize(at, 0);
    at
}

/// セクションの種類の既定の役割と旗。.NOS に置き場の無い種類は `None`。
fn role_for_kind(kind: SectionKind) -> Option<(u32, u32)> {
    Some(match kind {
        SectionKind::Text => (nos::NOS_ROLE_CODE, 0),
        SectionKind::Data => (nos::NOS_ROLE_DATA, 0),
        SectionKind::ReadOnlyData | SectionKind::ReadOnlyDataWithRel => (nos::NOS_ROLE_CONSTANT, 0),
        SectionKind::ReadOnlyString => (
            nos::NOS_ROLE_CONSTANT,
            nos::NOS_SECTION_MERGE | nos::NOS_SECTION_STRINGS,
        ),
        SectionKind::UninitializedData => (nos::NOS_ROLE_ZERO, 0),
        SectionKind::Tls => (nos::NOS_ROLE_TLS_DATA, 0),
        SectionKind::UninitializedTls => (nos::NOS_ROLE_TLS_ZERO, 0),
        SectionKind::Debug | SectionKind::DebugString => (nos::NOS_ROLE_DEBUG, 0),
        SectionKind::Other => (nos::NOS_ROLE_BLOB, 0),
        SectionKind::Linker => (nos::NOS_ROLE_DECLARATION, 0),
        _ => return None,
    })
}

impl<'a> Object<'a> {
    pub(crate) fn nos_section_info(
        &self,
        section: StandardSection,
    ) -> (&'static [u8], &'static [u8], SectionKind, SectionFlags) {
        match section {
            StandardSection::Text => (&[], &b".text"[..], SectionKind::Text, SectionFlags::None),
            StandardSection::Data => (&[], &b".data"[..], SectionKind::Data, SectionFlags::None),
            StandardSection::ReadOnlyData | StandardSection::ReadOnlyString => (
                &[],
                &b".rodata"[..],
                SectionKind::ReadOnlyData,
                SectionFlags::None,
            ),
            StandardSection::ReadOnlyDataWithRel => (
                &[],
                &b".data.rel.ro"[..],
                SectionKind::ReadOnlyDataWithRel,
                SectionFlags::None,
            ),
            StandardSection::UninitializedData => (
                &[],
                &b".bss"[..],
                SectionKind::UninitializedData,
                SectionFlags::None,
            ),
            StandardSection::Tls => (&[], &b".tdata"[..], SectionKind::Tls, SectionFlags::None),
            StandardSection::UninitializedTls => (
                &[],
                &b".tbss"[..],
                SectionKind::UninitializedTls,
                SectionFlags::None,
            ),
            // .NOS に無いもの。
            StandardSection::TlsVariables => {
                (&[], &[], SectionKind::TlsVariables, SectionFlags::None)
            }
            StandardSection::Common => (&[], &[], SectionKind::Common, SectionFlags::None),
            StandardSection::GnuProperty => (&[], &[], SectionKind::Note, SectionFlags::None),
            // DWARF の CFI は .NOS に無い。巻き戻しの記録（`NOS_ROLE_UNWIND`）は `struct nos_unwind` の並びで、
            // 親のセクションを持つので、標準のセクションとしては置かない。
            StandardSection::EhFrame => (&[], &[], SectionKind::Unknown, SectionFlags::None),
        }
    }

    pub(crate) fn nos_subsection_name(&self, section: &[u8], value: &[u8]) -> Vec<u8> {
        let mut name = section.to_vec();
        if !value.is_empty() {
            name.push(b'.');
            name.extend_from_slice(value);
        }
        name
    }

    pub(crate) fn nos_section_flags(&self, section: &Section<'_>) -> SectionFlags {
        match role_for_kind(section.kind) {
            Some((role, flags)) => SectionFlags::Nos { role, flags },
            None => SectionFlags::None,
        }
    }

    pub(crate) fn nos_translate_relocation(
        &self,
        relocation: &mut RelocationInternal,
    ) -> Result<()> {
        let (kind, encoding, size) = match relocation.flags {
            RelocationFlags::Generic {
                kind,
                encoding,
                size,
            } => (kind, encoding, size),
            RelocationFlags::Nos { .. } => return Ok(()),
            _ => return Err(Error(format!(".NOS に無いリロケーション {:?}", relocation))),
        };
        use RelocationEncoding as E;
        use RelocationKind as K;
        let nos_kind = match (kind, encoding, size) {
            (K::Absolute, E::Generic, 64) => nos::NOS_X86_64_ABS64,
            (K::Absolute, E::Generic, 32) => nos::NOS_X86_64_ABS32,
            (K::Absolute, E::X86Signed, 32) => nos::NOS_X86_64_ABS32S,
            (K::Relative, E::Generic | E::X86RipRelative | E::X86Signed, 32) => {
                nos::NOS_X86_64_PC32
            }
            (K::Relative, E::Generic, 64) => nos::NOS_X86_64_PC64,
            (K::Relative | K::PltRelative, E::X86Branch, 32) | (K::PltRelative, E::Generic, 32) => {
                nos::NOS_X86_64_BRANCH32
            }
            (K::GotRelative, E::Generic | E::X86RipRelative, 32) => nos::NOS_X86_64_SLOT32,
            (K::GotRelative, E::X86RipRelativeMovq, 32) => nos::NOS_X86_64_SLOT32_LOAD,
            (K::SectionOffset, E::Generic, 32) => nos::NOS_X86_64_SECTION32,
            (K::SectionOffset, E::Generic, 64) => nos::NOS_X86_64_SECTION64,
            (K::ImageOffset, E::Generic, 64) => nos::NOS_X86_64_IMAGE64,
            _ => return Err(Error(format!(".NOS に無いリロケーション {:?}", relocation))),
        };
        relocation.flags = RelocationFlags::Nos { kind: nos_kind };
        Ok(())
    }

    /// セクションの役割、旗、要素の大きさ。
    fn nos_section_role(&self, section: &Section<'_>) -> Result<(u32, u32, u32)> {
        let (role, flags) = match self.section_flags(section) {
            SectionFlags::Nos { role, flags } => (role, flags),
            _ => {
                return Err(Error(format!(
                    "セクション {} の種類 {:?} は .NOS に置き場が無い",
                    section.name().unwrap_or("<invalid>"),
                    section.kind
                )))
            }
        };
        let entry_bytes = if flags & nos::NOS_SECTION_MERGE != 0 {
            1
        } else {
            0
        };
        Ok((role, flags, entry_bytes))
    }

    pub(crate) fn nos_write(&self, buffer: &mut dyn WritableBuffer) -> Result<()> {
        let machine = nos::machine(self.architecture).ok_or_else(|| {
            Error(format!(".NOS に無いアーキテクチャ {:?}", self.architecture))
        })?;
        let mut strings = Strings(vec![0]);
        let mut group_of = vec![0u32; self.sections.len()];
        let mut groups = Vec::new();
        for (index, comdat) in self.comdats.iter().enumerate() {
            if !matches!(comdat.kind, ComdatKind::Any | ComdatKind::Unknown) {
                return Err(Error(format!(
                    ".NOS に無いグループの種類 {:?}",
                    comdat.kind
                )));
            }
            for section in &comdat.sections {
                group_of[section.0] = index as u32 + 1;
            }
            groups.push(nos::Group {
                symbol: U32::new(LE, comdat.symbol.0 as u32),
                rule: U32::new(LE, nos::NOS_GROUP_FIRST),
            });
        }

        // セクションの記述とリロケーション。中身の位置は、後でスライスの中の位置にする。
        let mut sections = Vec::with_capacity(self.sections.len());
        let mut relocations = Vec::new();
        for (index, section) in self.sections.iter().enumerate() {
            let (role, flags, entry_bytes) = self.nos_section_role(section)?;
            let name = section.name.as_slice();
            let dwarf_part = if role == nos::NOS_ROLE_DEBUG {
                nos::dwarf_part_from_section_name(name).ok_or_else(|| {
                    Error(format!(
                        ".NOS の DEBUG のセクション {:?} が DWARF の部分の名前でない",
                        section.name()
                    ))
                })?
            } else {
                0
            };
            if role == nos::NOS_ROLE_DECLARATION
                && ![
                    nos::NOS_SECTION_REQUIRES,
                    nos::NOS_SECTION_PROVIDES,
                    nos::NOS_SECTION_DRIVER,
                    nos::NOS_SECTION_RULES,
                    nos::NOS_SECTION_KERNEL,
                ]
                .iter()
                .any(|known| known.as_bytes() == name)
            {
                return Err(Error(format!("知らない .NOS の宣言 {:?}", section.name())));
            }
            if !section.align.is_power_of_two() || section.align > 1 << 30 {
                return Err(Error(format!(
                    ".NOS のセクションのアラインメント {} が 2 の冪でないか 2^30 を超える",
                    section.align
                )));
            }
            let first = relocations.len() as u64;
            for relocation in &section.relocations {
                let RelocationFlags::Nos { kind } = relocation.flags else {
                    return Err(Error(format!(
                        ".NOS の種類に直していないリロケーション {:?}",
                        relocation
                    )));
                };
                relocations.push(nos::Relocation {
                    offset: U64::new(LE, relocation.offset),
                    addend: I64::new(LE, relocation.addend),
                    kind: U32::new(LE, kind),
                    symbol: U32::new(LE, relocation.symbol.0 as u32),
                });
            }
            let priority = match role {
                nos::NOS_ROLE_INIT | nos::NOS_ROLE_FINI => nos::NOS_PRIORITY_DEFAULT,
                _ => 0,
            };
            sections.push(nos::Section {
                name: U32::new(LE, strings.add(name)?),
                role: U32::new(LE, role),
                align_shift: U32::new(LE, section.align.trailing_zeros()),
                flags: U32::new(LE, flags),
                group: U32::new(LE, group_of[index]),
                parent: U32::new(LE, 0),
                entry_bytes: U32::new(LE, entry_bytes),
                priority: U32::new(LE, priority),
                dwarf_part: U32::new(LE, dwarf_part),
                reserved: U32::new(LE, 0),
                offset: U64::new(LE, 0),
                bytes: U64::new(LE, section.size),
                relocation_first: U64::new(LE, first),
                relocation_count: U64::new(LE, section.relocations.len() as u64),
            });
        }

        let mut symbols = Vec::with_capacity(self.symbols.len());
        for symbol in &self.symbols {
            let section = match symbol.section {
                SymbolSection::None if symbol.kind == SymbolKind::File => nos::NOS_SYMBOL_ABSOLUTE,
                SymbolSection::Undefined => nos::NOS_SYMBOL_UNDEFINED,
                SymbolSection::Absolute => nos::NOS_SYMBOL_ABSOLUTE,
                SymbolSection::Section(id) => id.0 as u32 + 1,
                SymbolSection::None | SymbolSection::Common => {
                    return Err(Error(format!(
                        "シンボル {:?} の置き場 {:?} は .NOS に無い",
                        symbol.name().unwrap_or("<invalid>"),
                        symbol.section
                    )))
                }
            };
            let binding = if symbol.scope == SymbolScope::Compilation {
                nos::NOS_BINDING_LOCAL
            } else if symbol.weak {
                nos::NOS_BINDING_WEAK
            } else {
                nos::NOS_BINDING_GLOBAL
            };
            let kind = match symbol.kind {
                SymbolKind::Text => nos::NOS_SYMBOL_FUNCTION,
                SymbolKind::Data => nos::NOS_SYMBOL_DATA,
                SymbolKind::Tls => nos::NOS_SYMBOL_TLS,
                SymbolKind::Section => nos::NOS_SYMBOL_SECTION,
                SymbolKind::File => nos::NOS_SYMBOL_FILE,
                _ => nos::NOS_SYMBOL_NONE,
            };
            // 見え方は定義された GLOBAL と WEAK だけが持つ。LOCAL は IMAGE、未定義は EXPORTABLE と書く。
            let visibility = if binding == nos::NOS_BINDING_LOCAL {
                nos::NOS_VISIBILITY_IMAGE
            } else if section == nos::NOS_SYMBOL_UNDEFINED || symbol.scope != SymbolScope::Linkage {
                nos::NOS_VISIBILITY_EXPORTABLE
            } else {
                nos::NOS_VISIBILITY_IMAGE
            };
            symbols.push(nos::Symbol {
                name: U32::new(LE, strings.add(&symbol.name)?),
                section: U32::new(LE, section),
                value: U64::new(LE, symbol.value),
                size: U64::new(LE, symbol.size),
                binding,
                kind,
                visibility,
                flags: 0,
                reserved: U32::new(LE, 0),
            });
        }

        // スライス：ヘッダー、テーブルの一覧、STRINGS、SECTIONS、SYMBOLS、RELOCATIONS、GROUPS、セクションの中身。
        let mut slice = Vec::new();
        slice.resize(core::mem::size_of::<nos::ObjectHeader>(), 0);
        let list = align_to(&mut slice, 8);
        let table_count = 5usize;
        slice.resize(list + table_count * core::mem::size_of::<nos::Table>(), 0);
        let mut tables = Vec::with_capacity(table_count);
        let mut put_table =
            |slice: &mut Vec<u8>, kind: u32, flags: u32, entry: usize, data: &[u8]| {
                let at = align_to(slice, 8);
                slice.extend_from_slice(data);
                tables.push(nos::Table {
                    kind: U32::new(LE, kind),
                    flags: U32::new(LE, flags),
                    entry_bytes: U32::new(LE, entry as u32),
                    reserved: U32::new(LE, 0),
                    offset: U64::new(LE, at as u64),
                    bytes: U64::new(LE, data.len() as u64),
                });
                at
            };
        put_table(&mut slice, nos::NOS_OBJECT_STRINGS, 0, 0, &strings.0);
        let sections_at = put_table(
            &mut slice,
            nos::NOS_OBJECT_SECTIONS,
            nos::NOS_TABLE_CRITICAL,
            core::mem::size_of::<nos::Section>(),
            &sections
                .iter()
                .flat_map(|s| bytes_of(s).to_vec())
                .collect::<Vec<u8>>(),
        );
        put_table(
            &mut slice,
            nos::NOS_OBJECT_SYMBOLS,
            nos::NOS_TABLE_CRITICAL,
            core::mem::size_of::<nos::Symbol>(),
            &symbols
                .iter()
                .flat_map(|s| bytes_of(s).to_vec())
                .collect::<Vec<u8>>(),
        );
        put_table(
            &mut slice,
            nos::NOS_OBJECT_RELOCATIONS,
            nos::NOS_TABLE_CRITICAL,
            core::mem::size_of::<nos::Relocation>(),
            &relocations
                .iter()
                .flat_map(|r| bytes_of(r).to_vec())
                .collect::<Vec<u8>>(),
        );
        put_table(
            &mut slice,
            nos::NOS_OBJECT_GROUPS,
            nos::NOS_TABLE_CRITICAL,
            core::mem::size_of::<nos::Group>(),
            &groups
                .iter()
                .flat_map(|g| bytes_of(g).to_vec())
                .collect::<Vec<u8>>(),
        );
        for (index, section) in self.sections.iter().enumerate() {
            let role = sections[index].role.get(LE);
            if role == nos::NOS_ROLE_ZERO || role == nos::NOS_ROLE_TLS_ZERO {
                continue;
            }
            if section.data.len() as u64 != section.size {
                return Err(Error(format!(
                    ".NOS のセクション {:?} の中身が {} byte で、大きさ {} と違う",
                    section.name(),
                    section.data.len(),
                    section.size
                )));
            }
            let at = align_to(&mut slice, section.align.min(16) as usize);
            slice.extend_from_slice(&section.data);
            sections[index].offset = U64::new(LE, at as u64);
        }
        let section_bytes = core::mem::size_of::<nos::Section>();
        for (index, section) in sections.iter().enumerate() {
            let at = sections_at + index * section_bytes;
            slice[at..at + section_bytes].copy_from_slice(bytes_of(section));
        }
        for (index, table) in tables.iter().enumerate() {
            let at = list + index * core::mem::size_of::<nos::Table>();
            slice[at..at + core::mem::size_of::<nos::Table>()].copy_from_slice(bytes_of(table));
        }
        let head = nos::ObjectHeader {
            head_bytes: U32::new(LE, core::mem::size_of::<nos::ObjectHeader>() as u32),
            table_count: U32::new(LE, table_count as u32),
            table_bytes: U32::new(LE, core::mem::size_of::<nos::Table>() as u32),
            feature_count: U32::new(LE, 0),
            features: U64::new(LE, 0),
            tables: U64::new(LE, list as u64),
        };
        slice[..core::mem::size_of::<nos::ObjectHeader>()].copy_from_slice(bytes_of(&head));

        let file = nos::write_container(nos::NOS_KIND_OBJECT, machine, &slice);
        buffer
            .reserve(file.len())
            .map_err(|_| Error("書く先を確保できない".into()))?;
        buffer.write_bytes(&file);
        Ok(())
    }
}
