//! NOS のオブジェクト（`.NOBJ`）の書き（形は [`crate::nos`]、規則は Nocturne の `docs/nos.md` の 5 章）。
//!
//! 塊の種類は `SectionFlags::Nos` があればその `kind`、無ければ `SectionKind` から決める：
//! `Text` は `CODE`、`ReadOnlyData` / `ReadOnlyDataWithRel` / `ReadOnlyString` は `CONSTANT`、`Data` は `DATA`、
//! `UninitializedData` は `ZERO`、`Tls` は `THREAD_DATA`、`UninitializedTls` は `THREAD_ZERO`、`Other` は `ATTACHED`。
//! common シンボルと COMDAT グループは NOS に無い。書き換えの加数は項が持つ。

use alloc::vec::Vec;
use core::mem;

use crate::endian::{LittleEndian as LE, I64, U64};
use crate::nos;
use crate::pod::bytes_of;
use crate::write::{
    Error, Object, RelocationInternal, Result, Section, SectionFlags, SectionKind, StandardSection,
    SymbolSection, WritableBuffer,
};
use crate::{RelocationEncoding, RelocationFlags, RelocationKind, SymbolKind, SymbolScope};

/// `STRINGS`（位置と長さで指す UTF-8 列。終わりの 0 に頼らない）。
struct Strings(Vec<u8>);

impl Strings {
    fn add(&mut self, bytes: &[u8]) -> Result<(u64, u64)> {
        if bytes.is_empty() {
            return Ok((0, 0));
        }
        core::str::from_utf8(bytes)
            .map_err(|_| Error(format!("NOS の名前 {:?} が UTF-8 でない", bytes)))?;
        let at = self.0.len() as u64;
        self.0.extend_from_slice(bytes);
        Ok((at, bytes.len() as u64))
    }
}

fn align_to(buffer: &mut Vec<u8>, align: usize) -> usize {
    let at = buffer.len().next_multiple_of(align);
    buffer.resize(at, 0);
    at
}

/// セクションの種類の既定の塊の種類と旗。NOS に置き場の無い種類は `None`。
fn chunk_for_kind(kind: SectionKind) -> Option<(u64, u64)> {
    Some(match kind {
        SectionKind::Text => (nos::NOS_CHUNK_CODE, 0),
        SectionKind::ReadOnlyData
        | SectionKind::ReadOnlyDataWithRel
        | SectionKind::ReadOnlyString => (nos::NOS_CHUNK_CONSTANT, 0),
        SectionKind::Data => (nos::NOS_CHUNK_DATA, 0),
        SectionKind::UninitializedData => (nos::NOS_CHUNK_ZERO, 0),
        SectionKind::Tls => (nos::NOS_CHUNK_THREAD_DATA, 0),
        SectionKind::UninitializedTls => (nos::NOS_CHUNK_THREAD_ZERO, 0),
        SectionKind::Other => (nos::NOS_CHUNK_ATTACHED, 0),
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
            // NOS に無い標準セクション。
            StandardSection::TlsVariables => {
                (&[], &[], SectionKind::TlsVariables, SectionFlags::None)
            }
            StandardSection::Common => (&[], &[], SectionKind::Common, SectionFlags::None),
            StandardSection::GnuProperty => (&[], &[], SectionKind::Note, SectionFlags::None),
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
        match chunk_for_kind(section.kind) {
            Some((kind, flags)) => SectionFlags::Nos { kind, flags },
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
            _ => return Err(Error(format!("NOS に無い書き換え {:?}", relocation))),
        };
        use RelocationEncoding as E;
        use RelocationKind as K;
        let nos_kind = match (kind, encoding, size) {
            (K::Absolute, E::Generic, 64) => nos::NOS_RELOC_ABSOLUTE64,
            (K::Relative, E::Generic | E::X86RipRelative | E::X86Signed | E::X86Branch, 32)
            | (K::PltRelative, E::Generic | E::X86Branch, 32) => nos::NOS_RELOC_RELATIVE32,
            (K::Relative, E::Generic, 64) => nos::NOS_RELOC_RELATIVE64,
            (K::GotRelative, E::Generic | E::X86RipRelative | E::X86RipRelativeMovq, 32) => {
                nos::NOS_RELOC_WORD_RELATIVE32
            }
            (K::ImageOffset, E::Generic, 64) => nos::NOS_RELOC_IMAGE64,
            _ => return Err(Error(format!("NOS に無い書き換え {:?}", relocation))),
        };
        relocation.flags = RelocationFlags::Nos { kind: nos_kind };
        Ok(())
    }

    fn nos_chunk_kind(&self, section: &Section<'_>) -> Result<(u64, u64)> {
        match self.section_flags(section) {
            SectionFlags::Nos { kind, flags } => Ok((kind, flags)),
            _ => Err(Error(format!(
                "セクション {} の種類 {:?} は NOS に置き場が無い",
                section.name().unwrap_or("<invalid>"),
                section.kind
            ))),
        }
    }

    pub(crate) fn nos_write(&self, buffer: &mut dyn WritableBuffer) -> Result<()> {
        let arch_name = nos::architecture_name(self.architecture).ok_or_else(|| {
            Error(format!("NOS に無いアーキテクチャー {:?}", self.architecture))
        })?;
        if !self.comdats.is_empty() {
            return Err(Error("NOS に COMDAT グループの表は無い".into()));
        }

        let mut strings = Strings(Vec::new());
        let (arch_name_at, arch_name_bytes) = strings.add(arch_name.as_bytes())?;
        let architectures = [nos::Architecture {
            name: U64::new(LE, arch_name_at),
            name_bytes: U64::new(LE, arch_name_bytes),
            entry: U64::new(LE, 0),
            flags: U64::new(LE, 0),
            feature_first: U64::new(LE, 0),
            feature_count: U64::new(LE, 0),
        }];

        let mut chunks = Vec::with_capacity(self.sections.len());
        let mut relocations = Vec::new();
        for section in &self.sections {
            let (kind, flags) = self.nos_chunk_kind(section)?;
            if flags & !(nos::NOS_CHUNK_KEEP | nos::NOS_CHUNK_ASSUMED) != 0 {
                return Err(Error("知らない NOS の塊の旗".into()));
            }
            if flags & nos::NOS_CHUNK_ASSUMED != 0 && kind != nos::NOS_CHUNK_CODE {
                return Err(Error("NOS_CHUNK_ASSUMED は CODE の塊だけ".into()));
            }
            if !section.align.is_power_of_two() {
                return Err(Error(format!(
                    "NOS の塊のアラインメント {} が 2 の冪でない",
                    section.align
                )));
            }
            let has_content = !matches!(kind, nos::NOS_CHUNK_ZERO | nos::NOS_CHUNK_THREAD_ZERO);
            if !has_content && !section.relocations.is_empty() {
                return Err(Error("中身を持たない NOS の塊に書き換えは置けない".into()));
            }
            let (name_at, name_bytes) = if kind == nos::NOS_CHUNK_ATTACHED {
                if section.name.is_empty() {
                    return Err(Error("NOS の ATTACHED の塊に名前が無い".into()));
                }
                strings.add(&section.name)?
            } else {
                (0, 0)
            };

            let mut chunk_relocs = Vec::with_capacity(section.relocations.len());
            for relocation in &section.relocations {
                let RelocationFlags::Nos { kind: rkind } = relocation.flags else {
                    return Err(Error(format!(
                        "NOS の種類に直していない書き換え {:?}",
                        relocation
                    )));
                };
                let sym = if rkind == nos::NOS_RELOC_THREAD_INDEX_RELATIVE32 {
                    nos::NOS_NO_INDEX
                } else {
                    relocation.symbol.0 as u64
                };
                chunk_relocs.push(nos::Relocation {
                    offset: U64::new(LE, relocation.offset),
                    symbol: U64::new(LE, sym),
                    kind: U64::new(LE, rkind),
                    addend: I64::new(LE, relocation.addend),
                });
            }
            chunk_relocs.sort_by_key(|r| r.offset.get(LE));

            let (reloc_first, reloc_count) = if chunk_relocs.is_empty() {
                (0, 0)
            } else {
                let first = relocations.len() as u64;
                let count = chunk_relocs.len() as u64;
                relocations.extend(chunk_relocs);
                (first, count)
            };

            let entry_bytes = if kind == nos::NOS_CHUNK_UNWIND {
                mem::size_of::<nos::ObjUnwind>() as u64
            } else {
                0
            };
            chunks.push(nos::Chunk {
                kind: U64::new(LE, kind),
                flags: U64::new(LE, flags),
                unit: U64::new(LE, 0),
                align: U64::new(LE, section.align),
                data_offset: U64::new(LE, 0),
                bytes: U64::new(LE, section.size),
                reloc_first: U64::new(LE, reloc_first),
                reloc_count: U64::new(LE, reloc_count),
                name: U64::new(LE, name_at),
                name_bytes: U64::new(LE, name_bytes),
                table: U64::new(LE, 0),
                entry_bytes: U64::new(LE, entry_bytes),
                feature_first: U64::new(LE, 0),
                feature_count: U64::new(LE, 0),
            });
        }

        let mut symbols = Vec::with_capacity(self.symbols.len());
        for symbol in &self.symbols {
            if symbol.name.is_empty() {
                return Err(Error("NOS のシンボルに名前が無い".into()));
            }
            let (name_at, name_bytes) = strings.add(&symbol.name)?;
            let (defined, chunk_index) = match symbol.section {
                SymbolSection::Section(id) => (true, id.0 as u64),
                SymbolSection::Undefined => (false, nos::NOS_NO_INDEX),
                SymbolSection::None | SymbolSection::Absolute | SymbolSection::Common => {
                    return Err(Error(format!(
                        "シンボル {:?} の置き場 {:?} は NOS に無い",
                        symbol.name().unwrap_or("<invalid>"),
                        symbol.section
                    )));
                }
            };
            let scope = if defined && symbol.scope == SymbolScope::Compilation {
                nos::NOS_SCOPE_LOCAL
            } else {
                nos::NOS_SCOPE_IMAGE
            };
            let mut flags = 0u64;
            if defined {
                flags |= nos::NOS_SYM_DEFINED;
                let chunk_kind = chunks[chunk_index as usize].kind.get(LE);
                if matches!(
                    chunk_kind,
                    nos::NOS_CHUNK_THREAD_DATA | nos::NOS_CHUNK_THREAD_ZERO
                ) {
                    flags |= nos::NOS_SYM_THREAD;
                }
                if symbol.weak && scope == nos::NOS_SCOPE_IMAGE {
                    flags |= nos::NOS_SYM_REPEATABLE;
                }
                if symbol.scope == SymbolScope::Dynamic {
                    flags |= nos::NOS_SYM_EXPORT;
                }
            } else if symbol.kind == SymbolKind::Tls {
                flags |= nos::NOS_SYM_THREAD;
            }
            if symbol.kind == SymbolKind::Text {
                flags |= nos::NOS_SYM_FUNCTION;
            }
            symbols.push(nos::Symbol {
                name: U64::new(LE, name_at),
                name_bytes: U64::new(LE, name_bytes),
                shape: U64::new(LE, 0),
                shape_bytes: U64::new(LE, 0),
                scope: U64::new(LE, scope),
                flags: U64::new(LE, flags),
                chunk: U64::new(LE, chunk_index),
                offset: U64::new(LE, if defined { symbol.value } else { 0 }),
                size: U64::new(LE, if defined { symbol.size } else { 0 }),
                import_index: U64::new(LE, nos::NOS_NO_INDEX),
            });
        }

        // 表の一覧は (kind, NOS_NO_INDEX) の昇順：STRINGS(1), ARCHITECTURES(4), CHUNKS(28), SYMBOLS(29), RELOCATIONS(30)。
        let mut table_count = 2usize; // STRINGS + ARCHITECTURES
        if !chunks.is_empty() {
            table_count += 1;
        }
        if !symbols.is_empty() {
            table_count += 1;
        }
        if !relocations.is_empty() {
            table_count += 1;
        }

        let mut file = Vec::new();
        file.resize(mem::size_of::<nos::Head>(), 0);
        let list_at = align_to(&mut file, 8);
        file.resize(list_at + table_count * mem::size_of::<nos::Table>(), 0);

        let mut tables = Vec::with_capacity(table_count);
        let mut put_table = |file: &mut Vec<u8>, kind: u64, entry: usize, data: &[u8]| -> usize {
            let at = if data.is_empty() {
                0
            } else {
                let pos = align_to(file, 8);
                file.extend_from_slice(data);
                pos
            };
            tables.push(nos::Table {
                kind: U64::new(LE, kind),
                architecture: U64::new(LE, nos::NOS_NO_INDEX),
                offset: U64::new(LE, at as u64),
                bytes: U64::new(LE, data.len() as u64),
                entry_bytes: U64::new(LE, entry as u64),
                flags: U64::new(LE, 0),
            });
            at
        };

        put_table(&mut file, nos::NOS_TABLE_STRINGS, 0, &strings.0);
        put_table(
            &mut file,
            nos::NOS_TABLE_ARCHITECTURES,
            mem::size_of::<nos::Architecture>(),
            bytes_of(&architectures[0]),
        );

        let chunks_at = if !chunks.is_empty() {
            let mut raw = Vec::with_capacity(chunks.len() * mem::size_of::<nos::Chunk>());
            for c in &chunks {
                raw.extend_from_slice(bytes_of(c));
            }
            Some(put_table(
                &mut file,
                nos::NOS_TABLE_CHUNKS,
                mem::size_of::<nos::Chunk>(),
                &raw,
            ))
        } else {
            None
        };

        if !symbols.is_empty() {
            let mut raw = Vec::with_capacity(symbols.len() * mem::size_of::<nos::Symbol>());
            for s in &symbols {
                raw.extend_from_slice(bytes_of(s));
            }
            put_table(
                &mut file,
                nos::NOS_TABLE_SYMBOLS,
                mem::size_of::<nos::Symbol>(),
                &raw,
            );
        }

        if !relocations.is_empty() {
            let mut raw = Vec::with_capacity(relocations.len() * mem::size_of::<nos::Relocation>());
            for r in &relocations {
                raw.extend_from_slice(bytes_of(r));
            }
            put_table(
                &mut file,
                nos::NOS_TABLE_RELOCATIONS,
                mem::size_of::<nos::Relocation>(),
                &raw,
            );
        }

        // 各塊の中身を配置し、CHUNKS の data_offset を書き戻す。
        for (index, section) in self.sections.iter().enumerate() {
            let kind = chunks[index].kind.get(LE);
            if matches!(kind, nos::NOS_CHUNK_ZERO | nos::NOS_CHUNK_THREAD_ZERO) {
                continue;
            }
            if section.data.len() as u64 != section.size {
                return Err(Error(format!(
                    "NOS の塊 {:?} の中身が {} byte で、大きさ {} と違う",
                    section.name(),
                    section.data.len(),
                    section.size
                )));
            }
            if section.size == 0 {
                continue;
            }
            let align = (section.align.min(1 << 30) as usize).max(8);
            let at = align_to(&mut file, align);
            file.extend_from_slice(&section.data);
            chunks[index].data_offset = U64::new(LE, at as u64);
        }

        if let Some(at_base) = chunks_at {
            let stride = mem::size_of::<nos::Chunk>();
            for (index, chunk) in chunks.iter().enumerate() {
                let at = at_base + index * stride;
                file[at..at + stride].copy_from_slice(bytes_of(chunk));
            }
        }

        for (index, table) in tables.iter().enumerate() {
            let at = list_at + index * mem::size_of::<nos::Table>();
            file[at..at + mem::size_of::<nos::Table>()].copy_from_slice(bytes_of(table));
        }

        let head = nos::Head {
            magic: nos::NOS_MAGIC,
            kind: U64::new(LE, nos::NOS_KIND_OBJECT),
            head_bytes: U64::new(LE, mem::size_of::<nos::Head>() as u64),
            name: U64::new(LE, 0),
            name_bytes: U64::new(LE, 0),
            tables: U64::new(LE, list_at as u64),
            table_count: U64::new(LE, tables.len() as u64),
            table_bytes: U64::new(LE, mem::size_of::<nos::Table>() as u64),
        };
        file[..mem::size_of::<nos::Head>()].copy_from_slice(bytes_of(&head));

        buffer
            .reserve(file.len())
            .map_err(|_| Error("書く先を確保できない".into()))?;
        buffer.write_bytes(&file);
        Ok(())
    }
}
