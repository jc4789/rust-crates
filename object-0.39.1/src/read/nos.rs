//! NOS（Nocturne の実行ファイル形式）のオブジェクト、イメージ、デバッグ情報の読み
//! （形は [`crate::nos`]、規則は Nocturne の `docs/nos.md`）。
//!
//! オブジェクト（`.NOBJ`）は、塊（`CHUNKS`）をセクションとして、`SYMBOLS` をシンボルとして、`RELOCATIONS` を
//! リロケーションとして見せる。イメージ（`.NOS`・`.NLIB`・`.NDRV`・`.NKRN`）は、領域（`REGIONS`）をセグメントとして、
//! 添付のデータ（`ATTACHED`）をセクションとして、エクスポート（`EXPORTS`・`EXPORT_ADDRESSES`）とインポート
//! （`LIBRARIES`・`IMPORTS`）をそのまま見せる。デバッグ情報（`.NDBG`）は `DEBUG_FUNCTIONS` をシンボルとして見せる。
//! セクションの番号は 1 始まり。

use alloc::vec::Vec;
use core::cmp;
use core::marker::PhantomData;
use core::mem;
use core::str;

use crate::endian::LittleEndian as LE;
use crate::nos;
use crate::pod::Pod;
use crate::read::util::ByteString;
use crate::read::{
    self, Architecture, ComdatKind, CompressedData, CompressedFileRange, Error, Export, FileFlags,
    Import, NoDynamicRelocationIterator, Object, ObjectComdat, ObjectKind, ObjectSection,
    ObjectSegment, ObjectSymbol, ObjectSymbolTable, Permissions, ReadError, ReadRef, Relocation,
    RelocationEncoding, RelocationFlags, RelocationKind, RelocationMap, RelocationTarget, Result,
    SectionFlags, SectionIndex, SectionKind, SegmentFlags, SymbolFlags, SymbolIndex, SymbolKind,
    SymbolScope, SymbolSection,
};

/// ファイルの中の表：位置、長さ、1 項の大きさ（項に分けない表は 0）。
#[derive(Debug, Clone, Copy, Default)]
struct NosTable {
    at: u64,
    bytes: u64,
    stride: u64,
}

impl NosTable {
    fn count(&self) -> u64 {
        if self.stride == 0 {
            0
        } else {
            self.bytes / self.stride
        }
    }

    /// 後ろに欄を足した構造体の項：知っている分を読み、足りない後ろの欄は 0 と読む。
    fn entry_known<'data, T: Pod + Default, R: ReadRef<'data>>(
        &self,
        data: R,
        index: u64,
    ) -> Result<T> {
        if index >= self.count() {
            return Err(Error("NOS の表の番号が範囲の外"));
        }
        let take = cmp::min(self.stride, mem::size_of::<T>() as u64);
        let bytes = data
            .read_bytes_at(self.at + index * self.stride, take)
            .read_error("NOS の表の項が読めない")?;
        let mut out = T::default();
        crate::pod::bytes_of_mut(&mut out)[..take as usize].copy_from_slice(bytes);
        Ok(out)
    }

    /// `STRINGS` の中の `(offset, bytes)` の文字列（終わりの 0 に頼らない）。
    fn string<'data, R: ReadRef<'data>>(
        &self,
        data: R,
        offset: u64,
        bytes: u64,
    ) -> Result<&'data [u8]> {
        if bytes == 0 {
            if offset != 0 {
                return Err(Error("NOS の空の文字列の位置が 0 でない"));
            }
            return Ok(&[]);
        }
        if offset.checked_add(bytes).map_or(true, |end| end > self.bytes) {
            return Err(Error("NOS の文字列が STRINGS の外"));
        }
        data.read_bytes_at(self.at + offset, bytes)
            .read_error("NOS の文字列が読めない")
    }
}

fn known_table_min_entry(kind: u64) -> Option<u64> {
    Some(match kind {
        nos::NOS_TABLE_STRINGS | nos::NOS_TABLE_SHAPES | nos::NOS_TABLE_ADDRESS_MAP => 0,
        nos::NOS_TABLE_NAMES => mem::size_of::<nos::Name>() as u64,
        nos::NOS_TABLE_ARCHITECTURES => mem::size_of::<nos::Architecture>() as u64,
        nos::NOS_TABLE_REGIONS => mem::size_of::<nos::Region>() as u64,
        nos::NOS_TABLE_LIBRARIES => mem::size_of::<nos::Library>() as u64,
        nos::NOS_TABLE_IMPORTS => mem::size_of::<nos::Import>() as u64,
        nos::NOS_TABLE_EXPORTS => mem::size_of::<nos::Export>() as u64,
        nos::NOS_TABLE_EXPORT_ADDRESSES => mem::size_of::<nos::ExportAddress>() as u64,
        nos::NOS_TABLE_FORWARDS => mem::size_of::<nos::Forward>() as u64,
        nos::NOS_TABLE_PATHS => mem::size_of::<nos::Path>() as u64,
        nos::NOS_TABLE_CHOICES => mem::size_of::<nos::Choice>() as u64,
        nos::NOS_TABLE_THREAD => mem::size_of::<nos::Thread>() as u64,
        nos::NOS_TABLE_CONSTRUCTORS
        | nos::NOS_TABLE_THREAD_CONSTRUCTORS
        | nos::NOS_TABLE_DESTRUCTORS
        | nos::NOS_TABLE_THREAD_DESTRUCTORS => mem::size_of::<u64>() as u64,
        nos::NOS_TABLE_LANGUAGES => mem::size_of::<nos::Language>() as u64,
        nos::NOS_TABLE_UNWIND => mem::size_of::<nos::Unwind>() as u64,
        nos::NOS_TABLE_UNWIND_DESCS => mem::size_of::<nos::UnwindFrame>() as u64,
        nos::NOS_TABLE_ATTACHED => mem::size_of::<nos::Attached>() as u64,
        nos::NOS_TABLE_DEBUG_ID => mem::size_of::<nos::DebugId>() as u64,
        nos::NOS_TABLE_PROVENANCE => mem::size_of::<nos::Provenance>() as u64,
        nos::NOS_TABLE_DRIVER => mem::size_of::<nos::Driver>() as u64,
        nos::NOS_TABLE_DRIVER_RULES => mem::size_of::<nos::DriverTerm>() as u64,
        nos::NOS_TABLE_KERNEL => mem::size_of::<nos::Kernel>() as u64,
        nos::NOS_TABLE_CHUNKS => mem::size_of::<nos::Chunk>() as u64,
        nos::NOS_TABLE_SYMBOLS => mem::size_of::<nos::Symbol>() as u64,
        nos::NOS_TABLE_RELOCATIONS => mem::size_of::<nos::Relocation>() as u64,
        nos::NOS_TABLE_OBJECT_IMPORTS => mem::size_of::<nos::ObjImport>() as u64,
        nos::NOS_TABLE_OBJECT_PATHS => mem::size_of::<nos::ObjPath>() as u64,
        nos::NOS_TABLE_DEBUG_LINES => mem::size_of::<nos::DebugLine>() as u64,
        nos::NOS_TABLE_DEBUG_FUNCTIONS => mem::size_of::<nos::DebugFunction>() as u64,
        nos::NOS_TABLE_DEBUG_INLINES => mem::size_of::<nos::DebugInline>() as u64,
        nos::NOS_TABLE_OBJECT_DEBUG_LINES => mem::size_of::<nos::ObjDebugLine>() as u64,
        nos::NOS_TABLE_OBJECT_DEBUG_FUNCTIONS => mem::size_of::<nos::ObjDebugFunction>() as u64,
        _ => return None,
    })
}

fn is_image_kind(kind: u64) -> bool {
    matches!(
        kind,
        nos::NOS_KIND_PROGRAM
            | nos::NOS_KIND_LIBRARY
            | nos::NOS_KIND_DRIVER
            | nos::NOS_KIND_KERNEL
    )
}

/// NOS のオブジェクト、イメージ、またはデバッグ情報。
#[derive(Debug)]
pub struct NosFile<'data, R: ReadRef<'data> = &'data [u8]> {
    data: R,
    head: nos::Head,
    arch_index: u64,
    arch: nos::Architecture,
    architecture: Architecture,
    strings: NosTable,
    regions: NosTable,
    libraries: NosTable,
    imports: NosTable,
    exports: NosTable,
    export_addresses: NosTable,
    attached: NosTable,
    chunks: NosTable,
    symbols: NosTable,
    relocations: NosTable,
    debug_functions: NosTable,
    debug_lines: NosTable,
    object_debug_functions: NosTable,
    object_debug_lines: NosTable,
    marker: PhantomData<&'data ()>,
}

impl<'data, R: ReadRef<'data>> NosFile<'data, R> {
    /// NOS ファイル（`.NOS`・`.NLIB`・`.NDRV`・`.NKRN`・`.NOBJ`・`.NDBG`）を読む。
    pub fn parse(data: R) -> Result<Self> {
        let length = data.len().read_error("NOS ファイルの長さが分からない")?;
        let head = *data
            .read_at::<nos::Head>(0)
            .read_error("NOS の頭が読めない")?;
        if head.magic != nos::NOS_MAGIC {
            return Err(Error("NOS の magic が違う"));
        }
        let kind = head.kind.get(LE);
        if !(nos::NOS_KIND_PROGRAM..=nos::NOS_KIND_DEBUG).contains(&kind) {
            return Err(Error("知らない NOS ファイルの種類"));
        }
        let head_bytes = head.head_bytes.get(LE);
        if head_bytes < mem::size_of::<nos::Head>() as u64
            || head_bytes % 8 != 0
            || head_bytes > length
        {
            return Err(Error("NOS の頭の大きさが正しくない"));
        }
        let tables_at = head.tables.get(LE);
        let table_count = head.table_count.get(LE);
        let table_bytes = head.table_bytes.get(LE);
        let list_bytes = table_count
            .checked_mul(table_bytes)
            .ok_or(Error("NOS の表の一覧の大きさが溢れる"))?;
        if tables_at % 8 != 0
            || tables_at < head_bytes
            || table_bytes < mem::size_of::<nos::Table>() as u64
            || table_bytes % 8 != 0
            || tables_at
                .checked_add(list_bytes)
                .map_or(true, |end| end > length)
        {
            return Err(Error("NOS の表の一覧が正しくない"));
        }
        let table_list = NosTable {
            at: tables_at,
            bytes: list_bytes,
            stride: table_bytes,
        };

        // 並び（(kind, architecture) 昇順）と基本範囲を確かめ、STRINGS と ARCHITECTURES を先に取る。
        let mut strings = NosTable::default();
        let mut architectures = NosTable::default();
        let mut has_architectures = false;
        let mut has_regions = false;
        let mut has_debug_id = false;
        let mut prev: Option<(u64, u64)> = None;
        for i in 0..table_count {
            let t = table_list.entry_known::<nos::Table, _>(data, i)?;
            let t_kind = t.kind.get(LE);
            let t_arch = t.architecture.get(LE);
            let t_offset = t.offset.get(LE);
            let t_bytes = t.bytes.get(LE);
            let t_stride = t.entry_bytes.get(LE);
            let t_flags = t.flags.get(LE);
            if t_flags & !nos::NOS_TABLE_REQUIRED != 0 {
                return Err(Error("知らない NOS の表の旗"));
            }
            if let Some((pk, pa)) = prev {
                if t_kind < pk
                    || (t_kind == pk && (t_arch <= pa || t_arch == nos::NOS_NO_INDEX))
                {
                    return Err(Error("NOS の表の一覧が昇順でないか重複している"));
                }
            }
            prev = Some((t_kind, t_arch));
            if t_offset % 8 != 0 || t_stride % 8 != 0 {
                return Err(Error("NOS の表の位置か 1 項の大きさが 8 の倍数でない"));
            }
            let in_range = if t_bytes == 0 {
                t_offset == 0
            } else {
                t_offset
                    .checked_add(t_bytes)
                    .map_or(false, |end| end <= length)
            };
            if !in_range {
                return Err(Error("NOS の表がファイルの外"));
            }
            match known_table_min_entry(t_kind) {
                None => {
                    if t_flags & nos::NOS_TABLE_REQUIRED != 0 {
                        return Err(Error("知らない REQUIRED の NOS の表"));
                    }
                    continue;
                }
                Some(0) => {
                    if t_stride != 0 {
                        return Err(Error("NOS の byte 列の表が 1 項の大きさを持つ"));
                    }
                    if t_kind == nos::NOS_TABLE_SHAPES && t_bytes % 8 != 0 {
                        return Err(Error("NOS の SHAPES の大きさが 8 の倍数でない"));
                    }
                }
                Some(min_entry) => {
                    if t_stride < min_entry {
                        return Err(Error("NOS の表の 1 項の大きさが足りない"));
                    }
                    if t_kind == nos::NOS_TABLE_PROVENANCE {
                        if t_bytes < t_stride {
                            return Err(Error("NOS の PROVENANCE が小さすぎる"));
                        }
                    } else if t_bytes % t_stride != 0 {
                        return Err(Error("NOS の表の大きさが 1 項の大きさの倍数でない"));
                    }
                }
            }
            let tab = NosTable {
                at: t_offset,
                bytes: t_bytes,
                stride: t_stride,
            };
            match t_kind {
                nos::NOS_TABLE_STRINGS if t_arch == nos::NOS_NO_INDEX => strings = tab,
                nos::NOS_TABLE_ARCHITECTURES if t_arch == nos::NOS_NO_INDEX => {
                    architectures = tab;
                    has_architectures = true;
                }
                nos::NOS_TABLE_REGIONS if t_arch == nos::NOS_NO_INDEX => has_regions = true,
                nos::NOS_TABLE_DEBUG_ID if t_arch == nos::NOS_NO_INDEX => has_debug_id = true,
                _ => {}
            }
        }

        if !has_architectures || architectures.count() == 0 {
            return Err(Error("NOS の ARCHITECTURES が無い"));
        }
        if kind == nos::NOS_KIND_OBJECT && architectures.count() != 1 {
            return Err(Error("NOS のオブジェクトが複数のアーキテクチャーを持つ"));
        }
        if is_image_kind(kind) && !has_regions {
            return Err(Error("NOS のイメージに REGIONS が無い"));
        }
        if kind == nos::NOS_KIND_DEBUG && !has_debug_id {
            return Err(Error("NOS の .NDBG に DEBUG_ID が無い"));
        }

        // 知っているアーキテクチャーを優先して選び、無ければ先頭を選ぶ。
        let mut chosen_index = 0u64;
        let mut chosen_entry = architectures.entry_known::<nos::Architecture, _>(data, 0)?;
        let mut chosen_arch = Architecture::Unknown;
        for i in 0..architectures.count() {
            let entry = architectures.entry_known::<nos::Architecture, _>(data, i)?;
            let name = strings.string(data, entry.name.get(LE), entry.name_bytes.get(LE))?;
            let arch = nos::architecture_from_name(name);
            if i == 0 {
                chosen_index = 0;
                chosen_entry = entry;
                chosen_arch = arch;
            }
            if arch != Architecture::Unknown {
                chosen_index = i;
                chosen_entry = entry;
                chosen_arch = arch;
                break;
            }
        }

        let mut file = NosFile {
            data,
            head,
            arch_index: chosen_index,
            arch: chosen_entry,
            architecture: chosen_arch,
            strings,
            regions: NosTable::default(),
            libraries: NosTable::default(),
            imports: NosTable::default(),
            exports: NosTable::default(),
            export_addresses: NosTable::default(),
            attached: NosTable::default(),
            chunks: NosTable::default(),
            symbols: NosTable::default(),
            relocations: NosTable::default(),
            debug_functions: NosTable::default(),
            debug_lines: NosTable::default(),
            object_debug_functions: NosTable::default(),
            object_debug_lines: NosTable::default(),
            marker: PhantomData,
        };

        for i in 0..table_count {
            let t = table_list.entry_known::<nos::Table, _>(data, i)?;
            let t_kind = t.kind.get(LE);
            let t_arch = t.architecture.get(LE);
            if t_arch != nos::NOS_NO_INDEX {
                if kind == nos::NOS_KIND_OBJECT {
                    return Err(Error("NOS のオブジェクトにアーキテクチャー別の表がある"));
                }
                if t_arch >= architectures.count() {
                    return Err(Error("NOS の表の architecture が範囲の外"));
                }
                if t_arch != chosen_index {
                    continue;
                }
            }
            let tab = NosTable {
                at: t.offset.get(LE),
                bytes: t.bytes.get(LE),
                stride: t.entry_bytes.get(LE),
            };
            match t_kind {
                nos::NOS_TABLE_REGIONS => file.regions = tab,
                nos::NOS_TABLE_LIBRARIES => file.libraries = tab,
                nos::NOS_TABLE_IMPORTS => file.imports = tab,
                nos::NOS_TABLE_EXPORTS => file.exports = tab,
                nos::NOS_TABLE_EXPORT_ADDRESSES => file.export_addresses = tab,
                nos::NOS_TABLE_ATTACHED => file.attached = tab,
                nos::NOS_TABLE_CHUNKS => file.chunks = tab,
                nos::NOS_TABLE_SYMBOLS => file.symbols = tab,
                nos::NOS_TABLE_RELOCATIONS => file.relocations = tab,
                nos::NOS_TABLE_DEBUG_FUNCTIONS => file.debug_functions = tab,
                nos::NOS_TABLE_DEBUG_LINES => file.debug_lines = tab,
                nos::NOS_TABLE_OBJECT_DEBUG_FUNCTIONS => file.object_debug_functions = tab,
                nos::NOS_TABLE_OBJECT_DEBUG_LINES => file.object_debug_lines = tab,
                _ => {}
            }
        }

        if is_image_kind(kind) && file.export_addresses.count() != file.exports.count() {
            return Err(Error("NOS の EXPORTS と EXPORT_ADDRESSES の数が合わない"));
        }

        Ok(file)
    }

    /// ファイルの種類（`nos::NOS_KIND_*`）。
    pub fn nos_kind(&self) -> u64 {
        self.head.kind.get(LE)
    }

    /// ファイルの頭（`struct nos_head`）。
    pub fn head(&self) -> &nos::Head {
        &self.head
    }

    /// 選んだアーキテクチャーの NOS の名前（例：`"x86-64"`）。
    pub fn architecture_name(&self) -> Result<&'data [u8]> {
        self.strings
            .string(self.data, self.arch.name.get(LE), self.arch.name_bytes.get(LE))
    }

    fn section_count(&self) -> usize {
        match self.nos_kind() {
            nos::NOS_KIND_OBJECT => self.chunks.count() as usize,
            k if is_image_kind(k) => self.attached.count() as usize,
            _ => 0,
        }
    }

    fn section_at(&self, index: SectionIndex) -> Result<NosSection<'data, '_, R>> {
        let i = index
            .0
            .checked_sub(1)
            .ok_or(Error("NOS のセクションの番号が範囲の外"))?;
        let source = match self.nos_kind() {
            nos::NOS_KIND_OBJECT => {
                SectionSource::Chunk(self.chunks.entry_known::<nos::Chunk, _>(self.data, i as u64)?)
            }
            k if is_image_kind(k) => SectionSource::Attached(
                self.attached
                    .entry_known::<nos::Attached, _>(self.data, i as u64)?,
            ),
            _ => return Err(Error("NOS のセクションの番号が範囲の外")),
        };
        Ok(NosSection {
            file: self,
            index,
            source,
        })
    }

    fn symbol_count(&self) -> u64 {
        match self.nos_kind() {
            nos::NOS_KIND_OBJECT => self.symbols.count(),
            nos::NOS_KIND_DEBUG => self.debug_functions.count(),
            _ => self.exports.count(),
        }
    }

    fn symbol_at(&self, index: SymbolIndex) -> Result<NosSymbol<'data, '_, R>> {
        let i = index.0 as u64;
        let source = match self.nos_kind() {
            nos::NOS_KIND_OBJECT => {
                SymbolSource::Object(self.symbols.entry_known::<nos::Symbol, _>(self.data, i)?)
            }
            nos::NOS_KIND_DEBUG => SymbolSource::DebugFunction(
                self.debug_functions
                    .entry_known::<nos::DebugFunction, _>(self.data, i)?,
            ),
            _ => {
                let exp = self.exports.entry_known::<nos::Export, _>(self.data, i)?;
                let addr = self
                    .export_addresses
                    .entry_known::<nos::ExportAddress, _>(self.data, i)?;
                SymbolSource::Export(exp, addr)
            }
        };
        Ok(NosSymbol {
            file: self,
            index,
            source,
        })
    }
}

impl<'data, R: ReadRef<'data>> read::private::Sealed for NosFile<'data, R> {}

impl<'data, R: ReadRef<'data>> Object<'data> for NosFile<'data, R> {
    type Segment<'file>
        = NosSegment<'data, 'file, R>
    where
        Self: 'file,
        'data: 'file;
    type SegmentIterator<'file>
        = NosSegmentIterator<'data, 'file, R>
    where
        Self: 'file,
        'data: 'file;
    type Section<'file>
        = NosSection<'data, 'file, R>
    where
        Self: 'file,
        'data: 'file;
    type SectionIterator<'file>
        = NosSectionIterator<'data, 'file, R>
    where
        Self: 'file,
        'data: 'file;
    type Comdat<'file>
        = NosComdat<'data, 'file, R>
    where
        Self: 'file,
        'data: 'file;
    type ComdatIterator<'file>
        = NosComdatIterator<'data, 'file, R>
    where
        Self: 'file,
        'data: 'file;
    type Symbol<'file>
        = NosSymbol<'data, 'file, R>
    where
        Self: 'file,
        'data: 'file;
    type SymbolIterator<'file>
        = NosSymbolIterator<'data, 'file, R>
    where
        Self: 'file,
        'data: 'file;
    type SymbolTable<'file>
        = NosSymbolTable<'data, 'file, R>
    where
        Self: 'file,
        'data: 'file;
    type DynamicRelocationIterator<'file>
        = NoDynamicRelocationIterator
    where
        Self: 'file,
        'data: 'file;

    fn architecture(&self) -> Architecture {
        self.architecture
    }

    fn is_little_endian(&self) -> bool {
        true
    }

    fn is_64(&self) -> bool {
        true
    }

    fn kind(&self) -> ObjectKind {
        match self.nos_kind() {
            nos::NOS_KIND_OBJECT => ObjectKind::Relocatable,
            nos::NOS_KIND_PROGRAM | nos::NOS_KIND_KERNEL => ObjectKind::Executable,
            nos::NOS_KIND_LIBRARY | nos::NOS_KIND_DRIVER => ObjectKind::Dynamic,
            _ => ObjectKind::Unknown,
        }
    }

    fn segments(&self) -> NosSegmentIterator<'data, '_, R> {
        NosSegmentIterator {
            file: self,
            index: 0,
        }
    }

    fn section_by_name_bytes<'file>(
        &'file self,
        section_name: &[u8],
    ) -> Option<NosSection<'data, 'file, R>> {
        self.sections()
            .find(|section| section.name_bytes() == Ok(section_name))
    }

    fn section_by_index(&self, index: SectionIndex) -> Result<NosSection<'data, '_, R>> {
        self.section_at(index)
    }

    fn sections(&self) -> NosSectionIterator<'data, '_, R> {
        NosSectionIterator {
            file: self,
            next: 1,
        }
    }

    fn comdats(&self) -> NosComdatIterator<'data, '_, R> {
        NosComdatIterator {
            _marker: PhantomData,
        }
    }

    fn symbol_table(&self) -> Option<NosSymbolTable<'data, '_, R>> {
        if self.symbol_count() == 0 {
            return None;
        }
        Some(NosSymbolTable { file: self })
    }

    fn symbol_by_index(&self, index: SymbolIndex) -> Result<NosSymbol<'data, '_, R>> {
        self.symbol_at(index)
    }

    fn symbols(&self) -> NosSymbolIterator<'data, '_, R> {
        NosSymbolIterator {
            file: self,
            index: 0,
            count: self.symbol_count(),
        }
    }

    fn dynamic_symbol_table(&self) -> Option<NosSymbolTable<'data, '_, R>> {
        None
    }

    fn dynamic_symbols(&self) -> NosSymbolIterator<'data, '_, R> {
        NosSymbolIterator {
            file: self,
            index: 0,
            count: 0,
        }
    }

    fn dynamic_relocations(&self) -> Option<NoDynamicRelocationIterator> {
        None
    }

    fn imports(&self) -> Result<Vec<Import<'data>>> {
        let mut imports = Vec::new();
        for li in 0..self.libraries.count() {
            let lib = self.libraries.entry_known::<nos::Library, _>(self.data, li)?;
            let library = ByteString(self.strings.string(
                self.data,
                lib.name.get(LE),
                lib.name_bytes.get(LE),
            )?);
            let first = lib.import_first.get(LE);
            let count = lib.import_count.get(LE);
            let end = first
                .checked_add(count)
                .ok_or(Error("NOS の IMPORTS の範囲が溢れる"))?;
            for ii in first..end {
                let imp = self.imports.entry_known::<nos::Import, _>(self.data, ii)?;
                let name = ByteString(self.strings.string(
                    self.data,
                    imp.name.get(LE),
                    imp.name_bytes.get(LE),
                )?);
                imports.push(Import { library, name });
            }
        }
        Ok(imports)
    }

    fn exports(&self) -> Result<Vec<Export<'data>>> {
        let mut exports = Vec::new();
        for i in 0..self.exports.count() {
            let exp = self.exports.entry_known::<nos::Export, _>(self.data, i)?;
            let addr = self
                .export_addresses
                .entry_known::<nos::ExportAddress, _>(self.data, i)?;
            exports.push(Export {
                name: ByteString(self.strings.string(
                    self.data,
                    exp.name.get(LE),
                    exp.name_bytes.get(LE),
                )?),
                address: addr.offset.get(LE),
            });
        }
        Ok(exports)
    }

    fn has_debug_symbols(&self) -> bool {
        match self.nos_kind() {
            nos::NOS_KIND_DEBUG => {
                self.debug_functions.count() != 0 || self.debug_lines.count() != 0
            }
            nos::NOS_KIND_OBJECT => {
                self.object_debug_functions.count() != 0 || self.object_debug_lines.count() != 0
            }
            _ => false,
        }
    }

    fn relative_address_base(&self) -> u64 {
        0
    }

    fn entry(&self) -> u64 {
        self.arch.entry.get(LE)
    }

    fn flags(&self) -> FileFlags {
        FileFlags::None
    }
}

/// イメージの領域を回す。
#[derive(Debug)]
pub struct NosSegmentIterator<'data, 'file, R: ReadRef<'data> = &'data [u8]> {
    file: &'file NosFile<'data, R>,
    index: u64,
}

impl<'data, 'file, R: ReadRef<'data>> Iterator for NosSegmentIterator<'data, 'file, R> {
    type Item = NosSegment<'data, 'file, R>;

    fn next(&mut self) -> Option<Self::Item> {
        while self.index < self.file.regions.count() {
            let region = self
                .file
                .regions
                .entry_known::<nos::Region, _>(self.file.data, self.index)
                .ok()?;
            self.index += 1;
            let arch = region.architecture.get(LE);
            if arch != nos::NOS_NO_INDEX && arch != self.file.arch_index {
                continue;
            }
            return Some(NosSegment {
                file: self.file,
                region,
            });
        }
        None
    }
}

/// イメージの領域（`struct nos_region`）。
#[derive(Debug)]
pub struct NosSegment<'data, 'file, R: ReadRef<'data> = &'data [u8]> {
    file: &'file NosFile<'data, R>,
    region: nos::Region,
}

impl<'data, 'file, R: ReadRef<'data>> read::private::Sealed for NosSegment<'data, 'file, R> {}

impl<'data, 'file, R: ReadRef<'data>> ObjectSegment<'data> for NosSegment<'data, 'file, R> {
    fn address(&self) -> u64 {
        self.region.offset.get(LE)
    }

    fn size(&self) -> u64 {
        self.region.bytes.get(LE)
    }

    fn align(&self) -> u64 {
        self.region.align.get(LE)
    }

    fn file_range(&self) -> (u64, u64) {
        if self.region.kind.get(LE) == nos::NOS_REGION_ZERO {
            (0, 0)
        } else {
            (self.region.offset.get(LE), self.region.bytes.get(LE))
        }
    }

    fn data(&self) -> Result<&'data [u8]> {
        let (offset, size) = self.file_range();
        if size == 0 {
            return Ok(&[]);
        }
        self.file
            .data
            .read_bytes_at(offset, size)
            .read_error("NOS の領域の中身が読めない")
    }

    fn data_range(&self, address: u64, size: u64) -> Result<Option<&'data [u8]>> {
        Ok(read::util::data_range(
            self.data()?,
            self.address(),
            address,
            size,
        ))
    }

    fn name_bytes(&self) -> Result<Option<&[u8]>> {
        Ok(None)
    }

    fn name(&self) -> Result<Option<&str>> {
        Ok(None)
    }

    fn flags(&self) -> SegmentFlags {
        SegmentFlags::None
    }

    fn permissions(&self) -> Permissions {
        match self.region.kind.get(LE) {
            nos::NOS_REGION_CODE => Permissions::new(true, false, true),
            nos::NOS_REGION_CONSTANT | nos::NOS_REGION_BOUND => Permissions::new(true, false, false),
            nos::NOS_REGION_DATA | nos::NOS_REGION_DATA_BOUND | nos::NOS_REGION_ZERO => {
                Permissions::new(true, true, false)
            }
            _ => Permissions::new(true, false, false),
        }
    }
}

#[derive(Debug, Clone, Copy)]
enum SectionSource {
    Chunk(nos::Chunk),
    Attached(nos::Attached),
}

/// セクションを回す。
#[derive(Debug)]
pub struct NosSectionIterator<'data, 'file, R: ReadRef<'data> = &'data [u8]> {
    file: &'file NosFile<'data, R>,
    next: usize,
}

impl<'data, 'file, R: ReadRef<'data>> Iterator for NosSectionIterator<'data, 'file, R> {
    type Item = NosSection<'data, 'file, R>;

    fn next(&mut self) -> Option<Self::Item> {
        if self.next > self.file.section_count() {
            return None;
        }
        let section = self.file.section_at(SectionIndex(self.next)).ok()?;
        self.next += 1;
        Some(section)
    }
}

/// オブジェクトの塊（`CHUNKS`）か、イメージの添付のデータ（`ATTACHED`）。
#[derive(Debug)]
pub struct NosSection<'data, 'file, R: ReadRef<'data> = &'data [u8]> {
    file: &'file NosFile<'data, R>,
    index: SectionIndex,
    source: SectionSource,
}

impl<'data, 'file, R: ReadRef<'data>> read::private::Sealed for NosSection<'data, 'file, R> {}

impl<'data, 'file, R: ReadRef<'data>> ObjectSection<'data> for NosSection<'data, 'file, R> {
    type RelocationIterator = NosRelocationIterator<'data, 'file, R>;

    fn index(&self) -> SectionIndex {
        self.index
    }

    fn address(&self) -> u64 {
        0
    }

    fn size(&self) -> u64 {
        match self.source {
            SectionSource::Chunk(chunk) => chunk.bytes.get(LE),
            SectionSource::Attached(attached) => attached.bytes.get(LE),
        }
    }

    fn align(&self) -> u64 {
        match self.source {
            SectionSource::Chunk(chunk) => chunk.align.get(LE),
            SectionSource::Attached(_) => 1,
        }
    }

    fn file_range(&self) -> Option<(u64, u64)> {
        match self.source {
            SectionSource::Chunk(chunk) => match chunk.kind.get(LE) {
                nos::NOS_CHUNK_ZERO | nos::NOS_CHUNK_THREAD_ZERO => None,
                _ => Some((chunk.data_offset.get(LE), chunk.bytes.get(LE))),
            },
            SectionSource::Attached(attached) => {
                Some((attached.offset.get(LE), attached.bytes.get(LE)))
            }
        }
    }

    fn data(&self) -> Result<&'data [u8]> {
        let Some((offset, size)) = self.file_range() else {
            return Ok(&[]);
        };
        if size == 0 {
            return Ok(&[]);
        }
        self.file
            .data
            .read_bytes_at(offset, size)
            .read_error("NOS のセクションの中身が読めない")
    }

    fn data_range(&self, address: u64, size: u64) -> Result<Option<&'data [u8]>> {
        Ok(read::util::data_range(
            self.data()?,
            self.address(),
            address,
            size,
        ))
    }

    fn compressed_file_range(&self) -> Result<CompressedFileRange> {
        Ok(CompressedFileRange::none(self.file_range()))
    }

    fn compressed_data(&self) -> Result<CompressedData<'data>> {
        self.data().map(CompressedData::none)
    }

    fn name_bytes(&self) -> Result<&'data [u8]> {
        match self.source {
            SectionSource::Chunk(chunk) => self.file.strings.string(
                self.file.data,
                chunk.name.get(LE),
                chunk.name_bytes.get(LE),
            ),
            SectionSource::Attached(attached) => self.file.strings.string(
                self.file.data,
                attached.name.get(LE),
                attached.name_bytes.get(LE),
            ),
        }
    }

    fn name(&self) -> Result<&'data str> {
        str::from_utf8(self.name_bytes()?)
            .map_err(|_| Error("NOS のセクションの名前が UTF-8 でない"))
    }

    fn segment_name_bytes(&self) -> Result<Option<&[u8]>> {
        Ok(None)
    }

    fn segment_name(&self) -> Result<Option<&str>> {
        Ok(None)
    }

    fn kind(&self) -> SectionKind {
        match self.source {
            SectionSource::Chunk(chunk) => match chunk.kind.get(LE) {
                nos::NOS_CHUNK_CODE => SectionKind::Text,
                nos::NOS_CHUNK_CONSTANT => SectionKind::ReadOnlyData,
                nos::NOS_CHUNK_DATA => SectionKind::Data,
                nos::NOS_CHUNK_ZERO => SectionKind::UninitializedData,
                nos::NOS_CHUNK_THREAD_DATA => SectionKind::Tls,
                nos::NOS_CHUNK_THREAD_ZERO => SectionKind::UninitializedTls,
                nos::NOS_CHUNK_UNWIND => SectionKind::ReadOnlyData,
                nos::NOS_CHUNK_ATTACHED => SectionKind::Other,
                _ => SectionKind::Unknown,
            },
            SectionSource::Attached(_) => SectionKind::Other,
        }
    }

    fn relocations(&self) -> NosRelocationIterator<'data, 'file, R> {
        let (first, count) = match self.source {
            SectionSource::Chunk(chunk) => (chunk.reloc_first.get(LE), chunk.reloc_count.get(LE)),
            SectionSource::Attached(_) => (0, 0),
        };
        NosRelocationIterator {
            file: self.file,
            index: first,
            end: first.saturating_add(count),
        }
    }

    fn relocation_map(&self) -> Result<RelocationMap> {
        RelocationMap::new(self.file, self)
    }

    fn flags(&self) -> SectionFlags {
        match self.source {
            SectionSource::Chunk(chunk) => SectionFlags::Nos {
                kind: chunk.kind.get(LE),
                flags: chunk.flags.get(LE),
            },
            SectionSource::Attached(_) => SectionFlags::Nos {
                kind: nos::NOS_CHUNK_ATTACHED,
                flags: 0,
            },
        }
    }
}

/// 塊の書き換えの項を回す。
#[derive(Debug)]
pub struct NosRelocationIterator<'data, 'file, R: ReadRef<'data> = &'data [u8]> {
    file: &'file NosFile<'data, R>,
    index: u64,
    end: u64,
}

/// NOS の書き換えの種類の、形式に依らない表し方。
fn relocation_generic(kind: u64) -> (RelocationKind, RelocationEncoding, u8) {
    match kind {
        nos::NOS_RELOC_ABSOLUTE64 => (RelocationKind::Absolute, RelocationEncoding::Generic, 64),
        nos::NOS_RELOC_RELATIVE32 => (RelocationKind::Relative, RelocationEncoding::Generic, 32),
        nos::NOS_RELOC_IMAGE64 => (RelocationKind::ImageOffset, RelocationEncoding::Generic, 64),
        nos::NOS_RELOC_THREAD32 => (RelocationKind::Unknown, RelocationEncoding::Generic, 32),
        nos::NOS_RELOC_THREAD64 => (RelocationKind::Unknown, RelocationEncoding::Generic, 64),
        nos::NOS_RELOC_WORD_RELATIVE32 => {
            (RelocationKind::GotRelative, RelocationEncoding::Generic, 32)
        }
        nos::NOS_RELOC_THREAD_INDEX_RELATIVE32 => {
            (RelocationKind::Unknown, RelocationEncoding::Generic, 32)
        }
        nos::NOS_RELOC_RELATIVE64 => (RelocationKind::Relative, RelocationEncoding::Generic, 64),
        nos::NOS_RELOC_THREAD_DIRECT32 => {
            (RelocationKind::Unknown, RelocationEncoding::Generic, 32)
        }
        _ => (RelocationKind::Unknown, RelocationEncoding::Generic, 64),
    }
}

impl<'data, 'file, R: ReadRef<'data>> Iterator for NosRelocationIterator<'data, 'file, R> {
    type Item = (u64, Relocation);

    fn next(&mut self) -> Option<Self::Item> {
        if self.index >= self.end {
            return None;
        }
        let relocation = self
            .file
            .relocations
            .entry_known::<nos::Relocation, _>(self.file.data, self.index)
            .ok()?;
        self.index += 1;
        let kind = relocation.kind.get(LE);
        let (generic, encoding, size) = relocation_generic(kind);
        let sym = relocation.symbol.get(LE);
        let target = if sym == nos::NOS_NO_INDEX {
            RelocationTarget::Absolute
        } else {
            RelocationTarget::Symbol(SymbolIndex(sym as usize))
        };
        Some((
            relocation.offset.get(LE),
            Relocation {
                kind: generic,
                encoding,
                size,
                target,
                subtractor: None,
                addend: relocation.addend.get(LE),
                implicit_addend: false,
                flags: RelocationFlags::Nos { kind },
            },
        ))
    }
}

/// NOS には COMDAT グループの表が無い（`NOS_SYM_REPEATABLE` で表す）ため、常に空。
#[derive(Debug)]
pub struct NosComdatIterator<'data, 'file, R: ReadRef<'data> = &'data [u8]> {
    _marker: PhantomData<&'file NosFile<'data, R>>,
}

impl<'data, 'file, R: ReadRef<'data>> Iterator for NosComdatIterator<'data, 'file, R> {
    type Item = NosComdat<'data, 'file, R>;

    fn next(&mut self) -> Option<Self::Item> {
        None
    }
}

/// NOS の COMDAT（未使用）。
#[derive(Debug)]
pub struct NosComdat<'data, 'file, R: ReadRef<'data> = &'data [u8]> {
    _marker: PhantomData<&'file NosFile<'data, R>>,
}

impl<'data, 'file, R: ReadRef<'data>> read::private::Sealed for NosComdat<'data, 'file, R> {}

impl<'data, 'file, R: ReadRef<'data>> ObjectComdat<'data> for NosComdat<'data, 'file, R> {
    type SectionIterator = NosComdatSectionIterator<'data, 'file, R>;

    fn kind(&self) -> ComdatKind {
        ComdatKind::Unknown
    }

    fn symbol(&self) -> SymbolIndex {
        SymbolIndex(0)
    }

    fn name_bytes(&self) -> Result<&'data [u8]> {
        Ok(&[])
    }

    fn name(&self) -> Result<&'data str> {
        Ok("")
    }

    fn sections(&self) -> NosComdatSectionIterator<'data, 'file, R> {
        NosComdatSectionIterator {
            _marker: PhantomData,
        }
    }
}

/// NOS の COMDAT のセクション反復子（常に空）。
#[derive(Debug)]
pub struct NosComdatSectionIterator<'data, 'file, R: ReadRef<'data> = &'data [u8]> {
    _marker: PhantomData<&'file NosFile<'data, R>>,
}

impl<'data, 'file, R: ReadRef<'data>> Iterator for NosComdatSectionIterator<'data, 'file, R> {
    type Item = SectionIndex;

    fn next(&mut self) -> Option<SectionIndex> {
        None
    }
}

/// シンボルの一覧：オブジェクトの `SYMBOLS`、イメージの `EXPORTS`、または `.NDBG` の `DEBUG_FUNCTIONS`。
#[derive(Debug, Clone, Copy)]
pub struct NosSymbolTable<'data, 'file, R: ReadRef<'data> = &'data [u8]> {
    file: &'file NosFile<'data, R>,
}

impl<'data, 'file, R: ReadRef<'data>> read::private::Sealed for NosSymbolTable<'data, 'file, R> {}

impl<'data, 'file, R: ReadRef<'data>> ObjectSymbolTable<'data> for NosSymbolTable<'data, 'file, R> {
    type Symbol = NosSymbol<'data, 'file, R>;
    type SymbolIterator = NosSymbolIterator<'data, 'file, R>;

    fn symbols(&self) -> Self::SymbolIterator {
        self.file.symbols()
    }

    fn symbol_by_index(&self, index: SymbolIndex) -> Result<Self::Symbol> {
        self.file.symbol_at(index)
    }
}

/// シンボルを回す。
#[derive(Debug)]
pub struct NosSymbolIterator<'data, 'file, R: ReadRef<'data> = &'data [u8]> {
    file: &'file NosFile<'data, R>,
    index: u64,
    count: u64,
}

impl<'data, 'file, R: ReadRef<'data>> Iterator for NosSymbolIterator<'data, 'file, R> {
    type Item = NosSymbol<'data, 'file, R>;

    fn next(&mut self) -> Option<Self::Item> {
        if self.index >= self.count {
            return None;
        }
        let symbol = self.file.symbol_at(SymbolIndex(self.index as usize)).ok()?;
        self.index += 1;
        Some(symbol)
    }
}

#[derive(Debug, Clone, Copy)]
enum SymbolSource {
    Object(nos::Symbol),
    Export(nos::Export, nos::ExportAddress),
    DebugFunction(nos::DebugFunction),
}

/// オブジェクトのシンボル、イメージのエクスポート、または `.NDBG` の関数。
#[derive(Debug, Clone, Copy)]
pub struct NosSymbol<'data, 'file, R: ReadRef<'data> = &'data [u8]> {
    file: &'file NosFile<'data, R>,
    index: SymbolIndex,
    source: SymbolSource,
}

impl<'data, 'file, R: ReadRef<'data>> read::private::Sealed for NosSymbol<'data, 'file, R> {}

impl<'data, 'file, R: ReadRef<'data>> ObjectSymbol<'data> for NosSymbol<'data, 'file, R> {
    fn index(&self) -> SymbolIndex {
        self.index
    }

    fn name_bytes(&self) -> Result<&'data [u8]> {
        match self.source {
            SymbolSource::Object(symbol) => self.file.strings.string(
                self.file.data,
                symbol.name.get(LE),
                symbol.name_bytes.get(LE),
            ),
            SymbolSource::Export(exp, _) => self.file.strings.string(
                self.file.data,
                exp.name.get(LE),
                exp.name_bytes.get(LE),
            ),
            SymbolSource::DebugFunction(func) => self.file.strings.string(
                self.file.data,
                func.name.get(LE),
                func.name_bytes.get(LE),
            ),
        }
    }

    fn name(&self) -> Result<&'data str> {
        str::from_utf8(self.name_bytes()?)
            .map_err(|_| Error("NOS のシンボルの名前が UTF-8 でない"))
    }

    fn address(&self) -> u64 {
        match self.source {
            SymbolSource::Object(symbol) => symbol.offset.get(LE),
            SymbolSource::Export(_, addr) => addr.offset.get(LE),
            SymbolSource::DebugFunction(func) => func.start.get(LE),
        }
    }

    fn size(&self) -> u64 {
        match self.source {
            SymbolSource::Object(symbol) => symbol.size.get(LE),
            SymbolSource::Export(..) => 0,
            SymbolSource::DebugFunction(func) => func.length.get(LE),
        }
    }

    fn kind(&self) -> SymbolKind {
        match self.source {
            SymbolSource::Object(symbol) => {
                let flags = symbol.flags.get(LE);
                if flags & nos::NOS_SYM_FUNCTION != 0 {
                    SymbolKind::Text
                } else if flags & nos::NOS_SYM_THREAD != 0 {
                    SymbolKind::Tls
                } else if flags & nos::NOS_SYM_DEFINED != 0 {
                    SymbolKind::Data
                } else {
                    SymbolKind::Unknown
                }
            }
            SymbolSource::Export(..) => SymbolKind::Unknown,
            SymbolSource::DebugFunction(_) => SymbolKind::Text,
        }
    }

    fn section(&self) -> SymbolSection {
        match self.source {
            SymbolSource::Object(symbol) => {
                let flags = symbol.flags.get(LE);
                let chunk = symbol.chunk.get(LE);
                if flags & nos::NOS_SYM_DEFINED == 0 || chunk == nos::NOS_NO_INDEX {
                    SymbolSection::Undefined
                } else {
                    SymbolSection::Section(SectionIndex(chunk as usize + 1))
                }
            }
            SymbolSource::Export(..) | SymbolSource::DebugFunction(_) => SymbolSection::Unknown,
        }
    }

    fn is_undefined(&self) -> bool {
        match self.source {
            SymbolSource::Object(symbol) => symbol.flags.get(LE) & nos::NOS_SYM_DEFINED == 0,
            SymbolSource::Export(..) | SymbolSource::DebugFunction(_) => false,
        }
    }

    fn is_definition(&self) -> bool {
        match self.source {
            SymbolSource::Object(symbol) => symbol.flags.get(LE) & nos::NOS_SYM_DEFINED != 0,
            SymbolSource::Export(..) | SymbolSource::DebugFunction(_) => true,
        }
    }

    fn is_common(&self) -> bool {
        false
    }

    fn is_weak(&self) -> bool {
        match self.source {
            SymbolSource::Object(symbol) => symbol.flags.get(LE) & nos::NOS_SYM_REPEATABLE != 0,
            SymbolSource::Export(..) | SymbolSource::DebugFunction(_) => false,
        }
    }

    fn scope(&self) -> SymbolScope {
        match self.source {
            SymbolSource::Object(symbol) => {
                if symbol.scope.get(LE) == nos::NOS_SCOPE_LOCAL {
                    SymbolScope::Compilation
                } else {
                    let flags = symbol.flags.get(LE);
                    if flags & nos::NOS_SYM_DEFINED == 0 {
                        SymbolScope::Unknown
                    } else if flags & nos::NOS_SYM_EXPORT != 0 {
                        SymbolScope::Dynamic
                    } else {
                        SymbolScope::Linkage
                    }
                }
            }
            SymbolSource::Export(..) => SymbolScope::Dynamic,
            SymbolSource::DebugFunction(_) => SymbolScope::Compilation,
        }
    }

    fn is_global(&self) -> bool {
        match self.source {
            SymbolSource::Object(symbol) => symbol.scope.get(LE) == nos::NOS_SCOPE_IMAGE,
            SymbolSource::Export(..) => true,
            SymbolSource::DebugFunction(_) => false,
        }
    }

    fn is_local(&self) -> bool {
        !self.is_global()
    }

    fn flags(&self) -> SymbolFlags<SectionIndex, SymbolIndex> {
        SymbolFlags::None
    }
}
