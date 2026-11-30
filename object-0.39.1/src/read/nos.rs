//! .NOS のオブジェクトとイメージの読み（形は [`crate::nos`]、規則は Nocturne の `docs/nos.md`）。
//!
//! オブジェクトは、セクション、シンボル、リロケーション、グループ（COMDAT）をそのまま見せる。イメージ（プログラム、
//! ライブラリー、ドライバー、カーネル）は、リージョンをセグメントとして、マップしないツール用のデータ（`BLOBS`。rustc
//! の proc-macro のメタデータ `.rustc` など）と DWARF の部分（`.debug_<部分>`）をセクションとして、関数名（`NAMES`）を
//! シンボルとして、インポートとエクスポートをそのまま見せる。セクションの番号はテーブルの番号 + 1（シンボルの
//! `section` と同じ数え方）。
//!
//! fat binary は、知っているアーキテクチャの最初のスライスを読む。

use alloc::vec::Vec;
use core::cmp;
use core::fmt::Debug;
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

/// DWARF の部分のセクション名。番号は `nos::NOS_DWARF_*` - 1。
const DWARF_SECTION_NAMES: [&str; 18] = [
    ".debug_info",
    ".debug_abbrev",
    ".debug_line",
    ".debug_line_str",
    ".debug_str",
    ".debug_str_offsets",
    ".debug_addr",
    ".debug_rnglists",
    ".debug_loclists",
    ".debug_aranges",
    ".debug_names",
    ".debug_frame",
    ".debug_macro",
    ".debug_ranges",
    ".debug_loc",
    ".debug_types",
    ".debug_pubnames",
    ".debug_pubtypes",
];

/// ファイルの中のテーブル：中身の位置（ファイルの先頭から）と長さと、エントリーの大きさ（byte 列は 0）。
#[derive(Debug, Clone, Copy, Default)]
pub(crate) struct NosTable {
    pub(crate) at: u64,
    pub(crate) bytes: u64,
    pub(crate) stride: u64,
}

impl NosTable {
    fn count(&self) -> u64 {
        if self.stride == 0 {
            0
        } else {
            self.bytes / self.stride
        }
    }

    fn entry<'data, T: Pod, R: ReadRef<'data>>(&self, data: R, index: u64) -> Result<&'data T> {
        if index >= self.count() {
            return Err(Error(".NOS のテーブルの番号が範囲の外"));
        }
        data.read_at::<T>(self.at + index * self.stride)
            .read_error(".NOS のテーブルのエントリーが読めない")
    }

    /// 後ろに欄を足した構造体のエントリー：知る分を読み、要素の大きさに足りない後ろの欄は 0（拡張の規則）。
    fn entry_known<'data, T: Pod + Default, R: ReadRef<'data>>(&self, data: R, index: u64) -> Result<T> {
        if index >= self.count() {
            return Err(Error(".NOS のテーブルの番号が範囲の外"));
        }
        let take = cmp::min(self.stride, mem::size_of::<T>() as u64);
        let bytes = data
            .read_bytes_at(self.at + index * self.stride, take)
            .read_error(".NOS のテーブルのエントリーが読めない")?;
        let mut out = T::default();
        crate::pod::bytes_of_mut(&mut out)[..take as usize].copy_from_slice(bytes);
        Ok(out)
    }

    /// byte 列のテーブルの、offset から NUL までの名前。
    fn string<'data, R: ReadRef<'data>>(&self, data: R, offset: u32) -> Result<&'data [u8]> {
        let offset = u64::from(offset);
        if offset >= self.bytes {
            return Err(Error(".NOS の文字列の位置がテーブルの外"));
        }
        data.read_bytes_at_until(self.at + offset..self.at + self.bytes, 0)
            .read_error(".NOS の文字列が NUL で終わらない")
    }
}

/// 選んだスライス。
#[derive(Debug, Clone, Copy)]
pub(crate) struct NosSlice {
    pub(crate) kind: u32,
    pub(crate) offset: u64,
    pub(crate) bytes: u64,
    pub(crate) head: u64,
}

/// コンテナのヘッダーを確かめ、知っているアーキテクチャの最初のスライスを返す。
pub(crate) fn parse_slice<'data, R: ReadRef<'data>>(data: R) -> Result<NosSlice> {
    let header = data
        .read_at::<nos::FileHeader>(0)
        .read_error(".NOS のファイルのヘッダーが読めない")?;
    if header.magic != nos::NOS_MAGIC || header.format.get(LE) != nos::NOS_FORMAT {
        return Err(Error(".NOS の magic か format が違う"));
    }
    if (header.head_bytes.get(LE) as usize) < mem::size_of::<nos::FileHeader>()
        || (header.slice_bytes.get(LE) as usize) < mem::size_of::<nos::Slice>()
    {
        return Err(Error(
            ".NOS のファイルのヘッダーかスライスの大きさが足りない",
        ));
    }
    let length = data.len().read_error(".NOS のファイルの長さが分からない")?;
    for i in 0..u64::from(header.slice_count.get(LE)) {
        let at = header.slices.get(LE) + i * u64::from(header.slice_bytes.get(LE));
        let slice = data
            .read_at::<nos::Slice>(at)
            .read_error(".NOS のスライスの記述が読めない")?;
        if slice.machine.get(LE) != nos::NOS_MACHINE_X86_64 {
            continue;
        }
        let (offset, bytes, head) = (
            slice.offset.get(LE),
            slice.bytes.get(LE),
            slice.head.get(LE),
        );
        if offset.checked_add(bytes).map_or(true, |end| end > length) || head >= bytes {
            return Err(Error(".NOS のスライスがファイルの外"));
        }
        return Ok(NosSlice {
            kind: header.kind.get(LE),
            offset,
            bytes,
            head,
        });
    }
    Err(Error("知っているアーキテクチャの .NOS のスライスが無い"))
}

/// スライスのテーブルの一覧を読み、種類ごとに visit を呼ぶ。visit は知っている種類なら true を返す。知らない
/// CRITICAL のテーブルはエラー。
pub(crate) fn read_tables<'data, R: ReadRef<'data>>(
    data: R,
    slice: &NosSlice,
    list: u64,
    count: u32,
    stride: u32,
    mut visit: impl FnMut(u32, u32, NosTable) -> Result<bool>,
) -> Result<()> {
    if count != 0 && (stride as usize) < mem::size_of::<nos::Table>() {
        return Err(Error(".NOS のテーブルの一覧が読めない"));
    }
    for i in 0..u64::from(count) {
        let t = data
            .read_at::<nos::Table>(slice.offset + list + i * u64::from(stride))
            .read_error(".NOS のテーブルの一覧が読めない")?;
        let (offset, bytes, stride) = (
            t.offset.get(LE),
            t.bytes.get(LE),
            u64::from(t.entry_bytes.get(LE)),
        );
        if offset % 8 != 0
            || offset
                .checked_add(bytes)
                .map_or(true, |end| end > slice.bytes)
            || (stride != 0 && bytes % stride != 0)
        {
            return Err(Error(".NOS のテーブルがスライスの外"));
        }
        let table = NosTable {
            at: slice.offset + offset,
            bytes,
            stride,
        };
        let flags = t.flags.get(LE);
        if !visit(t.kind.get(LE), flags, table)? && flags & nos::NOS_TABLE_CRITICAL != 0 {
            return Err(Error("知らない CRITICAL の .NOS のテーブル"));
        }
    }
    Ok(())
}

/// エントリーが T 以上の大きさのテーブルか。
pub(crate) fn entries_of<T: Pod>(table: NosTable) -> Result<NosTable> {
    if (table.stride as usize) < mem::size_of::<T>() {
        return Err(Error(".NOS のテーブルのエントリーが小さすぎる"));
    }
    Ok(table)
}

/// 後ろに欄を足した構造体のテーブル：要素は最初の大きさ（`nos::NOS_MIN_*`）以上。読むのは `entry_known`。
pub(crate) fn entries_at_least(table: NosTable, min: u64) -> Result<NosTable> {
    if table.stride < min {
        return Err(Error(".NOS のテーブルのエントリーが小さすぎる"));
    }
    Ok(table)
}

/// byte 列のテーブルか。
pub(crate) fn bytes_of(table: NosTable) -> Result<NosTable> {
    if table.stride != 0 {
        return Err(Error(".NOS の byte 列のテーブルがエントリーの大きさを持つ"));
    }
    Ok(table)
}

/// .NOS のオブジェクトかイメージ。
#[derive(Debug)]
pub struct NosFile<'data, R: ReadRef<'data> = &'data [u8]> {
    data: R,
    slice: NosSlice,
    image: Option<&'data nos::Image>,
    strings: NosTable,
    sections: NosTable,
    symbols: NosTable,
    relocations: NosTable,
    groups: NosTable,
    regions: NosTable,
    requires: NosTable,
    provides: NosTable,
    imports: NosTable,
    exports: NosTable,
    names: NosTable,
    name_strings: NosTable,
    blobs: NosTable,
    blob_data: NosTable,
    dwarf: Vec<(u32, NosTable)>,
    marker: PhantomData<&'data ()>,
}

impl<'data, R: ReadRef<'data>> NosFile<'data, R> {
    /// オブジェクトかイメージのファイルを読む。アーカイブは [`crate::read::archive::ArchiveFile`]。
    pub fn parse(data: R) -> Result<Self> {
        let slice = parse_slice(data)?;
        let mut file = NosFile {
            data,
            slice,
            image: None,
            strings: NosTable::default(),
            sections: NosTable::default(),
            symbols: NosTable::default(),
            relocations: NosTable::default(),
            groups: NosTable::default(),
            regions: NosTable::default(),
            requires: NosTable::default(),
            provides: NosTable::default(),
            imports: NosTable::default(),
            exports: NosTable::default(),
            names: NosTable::default(),
            name_strings: NosTable::default(),
            blobs: NosTable::default(),
            blob_data: NosTable::default(),
            dwarf: Vec::new(),
            marker: PhantomData,
        };
        match slice.kind {
            nos::NOS_KIND_OBJECT => file.parse_object()?,
            nos::NOS_KIND_PROGRAM
            | nos::NOS_KIND_LIBRARY
            | nos::NOS_KIND_DRIVER
            | nos::NOS_KIND_KERNEL => file.parse_image()?,
            _ => return Err(Error(".NOS のオブジェクトでもイメージでもない")),
        }
        Ok(file)
    }

    fn parse_object(&mut self) -> Result<()> {
        let slice = self.slice;
        let head = self
            .data
            .read_at::<nos::ObjectHeader>(slice.offset + slice.head)
            .read_error(".NOS のオブジェクトのヘッダーが読めない")?;
        if (head.head_bytes.get(LE) as usize) < mem::size_of::<nos::ObjectHeader>() {
            return Err(Error(".NOS のオブジェクトのヘッダーの大きさが足りない"));
        }
        let (mut strings, mut sections, mut symbols, mut relocations, mut groups) =
            Default::default();
        read_tables(
            self.data,
            &slice,
            head.tables.get(LE),
            head.table_count.get(LE),
            head.table_bytes.get(LE),
            |kind, _, table| {
                match kind {
                    nos::NOS_OBJECT_STRINGS => strings = bytes_of(table)?,
                    nos::NOS_OBJECT_SECTIONS => sections = entries_of::<nos::Section>(table)?,
                    nos::NOS_OBJECT_SYMBOLS => symbols = entries_of::<nos::Symbol>(table)?,
                    nos::NOS_OBJECT_RELOCATIONS => {
                        relocations = entries_of::<nos::Relocation>(table)?
                    }
                    nos::NOS_OBJECT_GROUPS => groups = entries_of::<nos::Group>(table)?,
                    _ => return Ok(false),
                }
                Ok(true)
            },
        )?;
        self.strings = strings;
        self.sections = sections;
        self.symbols = symbols;
        self.relocations = relocations;
        self.groups = groups;
        Ok(())
    }

    fn parse_image(&mut self) -> Result<()> {
        let slice = self.slice;
        let image = self
            .data
            .read_at::<nos::Image>(slice.offset + slice.head)
            .read_error(".NOS のイメージのヘッダーが読めない")?;
        if (image.head_bytes.get(LE) as usize) < mem::size_of::<nos::Image>() {
            return Err(Error(".NOS のイメージのヘッダーの大きさが足りない"));
        }
        let region_bytes = u64::from(image.region_bytes.get(LE));
        if (region_bytes as usize) < mem::size_of::<nos::Region>()
            && image.region_count.get(LE) != 0
        {
            return Err(Error(".NOS のリージョンの記述の大きさが足りない"));
        }
        self.regions = NosTable {
            at: slice.offset + image.regions.get(LE),
            bytes: u64::from(image.region_count.get(LE)) * region_bytes,
            stride: region_bytes,
        };
        let mut found: [NosTable; nos::NOS_IMAGE_TLS_ARGUMENTS as usize + 1] = Default::default();
        let mut dwarf = Vec::new();
        read_tables(
            self.data,
            &slice,
            image.tables.get(LE),
            image.table_count.get(LE),
            image.table_bytes.get(LE),
            |kind, _, table| {
                if kind > nos::NOS_IMAGE_DWARF
                    && kind - nos::NOS_IMAGE_DWARF <= nos::NOS_DWARF_PUBTYPES
                {
                    dwarf.push((kind - nos::NOS_IMAGE_DWARF, bytes_of(table)?));
                    return Ok(true);
                }
                let table = match kind {
                    nos::NOS_IMAGE_STRINGS
                    | nos::NOS_IMAGE_NAME_STRINGS
                    | nos::NOS_IMAGE_BLOB_DATA
                    | nos::NOS_IMAGE_RELOCATION_DATA => bytes_of(table)?,
                    nos::NOS_IMAGE_REQUIRES | nos::NOS_IMAGE_PROVIDES => {
                        entries_at_least(table, nos::NOS_MIN_PROVIDER)?
                    }
                    nos::NOS_IMAGE_IMPORTS => entries_at_least(table, nos::NOS_MIN_IMPORT)?,
                    nos::NOS_IMAGE_EXPORTS => entries_at_least(table, nos::NOS_MIN_EXPORT)?,
                    nos::NOS_IMAGE_FORWARDS => entries_at_least(table, nos::NOS_MIN_FORWARD)?,
                    nos::NOS_IMAGE_REPLACEMENTS => {
                        entries_at_least(table, nos::NOS_MIN_REPLACEMENT)?
                    }
                    nos::NOS_IMAGE_TLS_ARGUMENTS => {
                        entries_at_least(table, nos::NOS_MIN_TLS_ARGUMENT)?
                    }
                    nos::NOS_IMAGE_NAMES => entries_of::<nos::Name>(table)?,
                    nos::NOS_IMAGE_BLOBS => entries_of::<nos::Blob>(table)?,
                    nos::NOS_IMAGE_RELOCATIONS
                    | nos::NOS_IMAGE_DRIVER
                    | nos::NOS_IMAGE_RULES
                    | nos::NOS_IMAGE_KERNEL => table,
                    _ => return Ok(false),
                };
                found[kind as usize] = table;
                Ok(true)
            },
        )?;
        self.image = Some(image);
        self.strings = found[nos::NOS_IMAGE_STRINGS as usize];
        self.requires = found[nos::NOS_IMAGE_REQUIRES as usize];
        self.provides = found[nos::NOS_IMAGE_PROVIDES as usize];
        self.imports = found[nos::NOS_IMAGE_IMPORTS as usize];
        self.exports = found[nos::NOS_IMAGE_EXPORTS as usize];
        self.names = found[nos::NOS_IMAGE_NAMES as usize];
        self.name_strings = found[nos::NOS_IMAGE_NAME_STRINGS as usize];
        self.blobs = found[nos::NOS_IMAGE_BLOBS as usize];
        self.blob_data = found[nos::NOS_IMAGE_BLOB_DATA as usize];
        dwarf.sort_by_key(|&(part, _)| part);
        self.dwarf = dwarf;
        Ok(())
    }

    /// ファイルの種類（`nos::NOS_KIND_*`）。
    pub fn nos_kind(&self) -> u32 {
        self.slice.kind
    }

    /// イメージのヘッダー。オブジェクトでは `None`。
    pub fn image_header(&self) -> Option<&'data nos::Image> {
        self.image
    }

    fn section_count(&self) -> usize {
        if self.image.is_some() {
            self.blobs.count() as usize + self.dwarf.len()
        } else {
            self.sections.count() as usize
        }
    }

    fn section_at(&self, index: SectionIndex) -> Result<NosSection<'data, '_, R>> {
        let i = index
            .0
            .checked_sub(1)
            .ok_or(Error(".NOS のセクションの番号が範囲の外"))?;
        let source = if self.image.is_none() {
            SectionSource::Object(self.sections.entry(self.data, i as u64)?)
        } else if (i as u64) < self.blobs.count() {
            SectionSource::Blob(self.blobs.entry(self.data, i as u64)?)
        } else {
            let (part, table) = *self
                .dwarf
                .get(i - self.blobs.count() as usize)
                .ok_or(Error(".NOS のセクションの番号が範囲の外"))?;
            SectionSource::Dwarf(part, table)
        };
        Ok(NosSection {
            file: self,
            index,
            source,
        })
    }

    fn symbol_count(&self) -> u64 {
        if self.image.is_some() {
            self.names.count()
        } else {
            self.symbols.count()
        }
    }

    fn symbol_at(&self, index: SymbolIndex) -> Result<NosSymbol<'data, '_, R>> {
        let source = if self.image.is_some() {
            SymbolSource::Name(self.names.entry(self.data, index.0 as u64)?)
        } else {
            SymbolSource::Object(self.symbols.entry(self.data, index.0 as u64)?)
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
        Architecture::X86_64
    }

    fn is_little_endian(&self) -> bool {
        true
    }

    fn is_64(&self) -> bool {
        true
    }

    fn kind(&self) -> ObjectKind {
        match self.slice.kind {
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
            file: self,
            index: 0,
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
        for i in 0..self.imports.count() {
            let import = self.imports.entry_known::<nos::Import, _>(self.data, i)?;
            // 自分の提供者へのインポート（NOS_IMPORT_OWN）の provider は PROVIDES の番号
            let providers = if import.flags.get(LE) & nos::NOS_IMPORT_OWN != 0 {
                &self.provides
            } else {
                &self.requires
            };
            let provider = providers
                .entry_known::<nos::Provider, _>(self.data, u64::from(import.provider.get(LE)))?;
            imports.push(Import {
                library: ByteString(self.strings.string(self.data, provider.name.get(LE))?),
                name: ByteString(self.strings.string(self.data, import.name.get(LE))?),
            });
        }
        Ok(imports)
    }

    fn exports(&self) -> Result<Vec<Export<'data>>> {
        let mut exports = Vec::new();
        for i in 0..self.exports.count() {
            let export = self.exports.entry_known::<nos::Export, _>(self.data, i)?;
            exports.push(Export {
                name: ByteString(self.strings.string(self.data, export.name.get(LE))?),
                address: export.address.get(LE),
            });
        }
        Ok(exports)
    }

    fn has_debug_symbols(&self) -> bool {
        if self.image.is_some() {
            return !self.dwarf.is_empty();
        }
        self.sections()
            .any(|section| section.kind() == SectionKind::Debug)
    }

    fn relative_address_base(&self) -> u64 {
        0
    }

    fn entry(&self) -> u64 {
        self.image.map_or(0, |image| image.entry.get(LE))
    }

    fn flags(&self) -> FileFlags {
        FileFlags::None
    }
}

/// イメージのリージョンを回す。
#[derive(Debug)]
pub struct NosSegmentIterator<'data, 'file, R: ReadRef<'data> = &'data [u8]> {
    file: &'file NosFile<'data, R>,
    index: u64,
}

impl<'data, 'file, R: ReadRef<'data>> Iterator for NosSegmentIterator<'data, 'file, R> {
    type Item = NosSegment<'data, 'file, R>;

    fn next(&mut self) -> Option<Self::Item> {
        let region = self
            .file
            .regions
            .entry::<nos::Region, _>(self.file.data, self.index)
            .ok()?;
        self.index += 1;
        Some(NosSegment {
            file: self.file,
            region,
        })
    }
}

/// イメージのリージョン。
#[derive(Debug)]
pub struct NosSegment<'data, 'file, R: ReadRef<'data> = &'data [u8]> {
    file: &'file NosFile<'data, R>,
    region: &'data nos::Region,
}

impl<'data, 'file, R: ReadRef<'data>> read::private::Sealed for NosSegment<'data, 'file, R> {}

impl<'data, 'file, R: ReadRef<'data>> ObjectSegment<'data> for NosSegment<'data, 'file, R> {
    fn address(&self) -> u64 {
        self.region.address.get(LE)
    }

    fn size(&self) -> u64 {
        self.region.memory_bytes.get(LE)
    }

    fn align(&self) -> u64 {
        self.file
            .image
            .map_or(1, |image| 1u64 << image.page_shift.get(LE).min(63))
    }

    fn file_range(&self) -> (u64, u64) {
        (
            self.file.slice.offset + self.region.file_offset.get(LE),
            self.region.file_bytes.get(LE),
        )
    }

    fn data(&self) -> Result<&'data [u8]> {
        let (offset, size) = self.file_range();
        self.file
            .data
            .read_bytes_at(offset, size)
            .read_error(".NOS のリージョンの中身が読めない")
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
            nos::NOS_REGION_DATA => Permissions::new(true, true, false),
            _ => Permissions::new(true, false, false),
        }
    }
}

#[derive(Debug, Clone, Copy)]
enum SectionSource<'data> {
    Object(&'data nos::Section),
    Blob(&'data nos::Blob),
    Dwarf(u32, NosTable),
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

/// オブジェクトのセクションか、イメージのツール用のデータか DWARF の部分。
#[derive(Debug)]
pub struct NosSection<'data, 'file, R: ReadRef<'data> = &'data [u8]> {
    file: &'file NosFile<'data, R>,
    index: SectionIndex,
    source: SectionSource<'data>,
}

impl<'data, 'file, R: ReadRef<'data>> NosSection<'data, 'file, R> {
    fn role(&self) -> u32 {
        match self.source {
            SectionSource::Object(section) => section.role.get(LE),
            SectionSource::Blob(_) => nos::NOS_ROLE_BLOB,
            SectionSource::Dwarf(..) => nos::NOS_ROLE_DEBUG,
        }
    }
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
            SectionSource::Object(section) => section.bytes.get(LE),
            SectionSource::Blob(blob) => blob.bytes.get(LE),
            SectionSource::Dwarf(_, table) => table.bytes,
        }
    }

    fn align(&self) -> u64 {
        match self.source {
            SectionSource::Object(section) => 1u64 << section.align_shift.get(LE).min(63),
            SectionSource::Blob(_) | SectionSource::Dwarf(..) => 1,
        }
    }

    fn file_range(&self) -> Option<(u64, u64)> {
        match self.source {
            SectionSource::Object(section) => match section.role.get(LE) {
                nos::NOS_ROLE_ZERO | nos::NOS_ROLE_TLS_ZERO => None,
                _ => Some((
                    self.file.slice.offset + section.offset.get(LE),
                    section.bytes.get(LE),
                )),
            },
            SectionSource::Blob(blob) => Some((
                self.file.blob_data.at + blob.offset.get(LE),
                blob.bytes.get(LE),
            )),
            SectionSource::Dwarf(_, table) => Some((table.at, table.bytes)),
        }
    }

    fn data(&self) -> Result<&'data [u8]> {
        let Some((offset, size)) = self.file_range() else {
            return Ok(&[]);
        };
        if let SectionSource::Blob(_) = self.source {
            let end = offset.checked_add(size);
            let table_end = self.file.blob_data.at + self.file.blob_data.bytes;
            if end.map_or(true, |end| end > table_end) {
                return Err(Error(".NOS のツール用のデータが BLOB_DATA の外"));
            }
        }
        self.file
            .data
            .read_bytes_at(offset, size)
            .read_error(".NOS のセクションの中身が読めない")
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
            SectionSource::Object(section) => self
                .file
                .strings
                .string(self.file.data, section.name.get(LE)),
            SectionSource::Blob(blob) => {
                self.file.strings.string(self.file.data, blob.name.get(LE))
            }
            SectionSource::Dwarf(part, _) => Ok(DWARF_SECTION_NAMES[part as usize - 1].as_bytes()),
        }
    }

    fn name(&self) -> Result<&'data str> {
        str::from_utf8(self.name_bytes()?)
            .map_err(|_| Error(".NOS のセクションの名前が UTF-8 でない"))
    }

    fn segment_name_bytes(&self) -> Result<Option<&[u8]>> {
        Ok(None)
    }

    fn segment_name(&self) -> Result<Option<&str>> {
        Ok(None)
    }

    fn kind(&self) -> SectionKind {
        match self.role() {
            nos::NOS_ROLE_CODE => SectionKind::Text,
            nos::NOS_ROLE_CONSTANT => match self.source {
                SectionSource::Object(section)
                    if section.flags.get(LE) & nos::NOS_SECTION_STRINGS != 0 =>
                {
                    SectionKind::ReadOnlyString
                }
                _ => SectionKind::ReadOnlyData,
            },
            nos::NOS_ROLE_DATA => SectionKind::Data,
            nos::NOS_ROLE_ZERO => SectionKind::UninitializedData,
            nos::NOS_ROLE_TLS_DATA => SectionKind::Tls,
            nos::NOS_ROLE_TLS_ZERO => SectionKind::UninitializedTls,
            nos::NOS_ROLE_INIT | nos::NOS_ROLE_FINI => SectionKind::ReadOnlyDataWithRel,
            nos::NOS_ROLE_UNWIND => SectionKind::ReadOnlyData,
            nos::NOS_ROLE_DEBUG => SectionKind::Debug,
            nos::NOS_ROLE_DECLARATION => SectionKind::Linker,
            nos::NOS_ROLE_BLOB => SectionKind::Other,
            nos::NOS_ROLE_STACK_SIZES => SectionKind::Metadata,
            _ => SectionKind::Unknown,
        }
    }

    fn relocations(&self) -> NosRelocationIterator<'data, 'file, R> {
        let (first, count) = match self.source {
            SectionSource::Object(section) => (
                section.relocation_first.get(LE),
                section.relocation_count.get(LE),
            ),
            SectionSource::Blob(_) | SectionSource::Dwarf(..) => (0, 0),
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
        let flags = match self.source {
            SectionSource::Object(section) => section.flags.get(LE),
            SectionSource::Blob(_) | SectionSource::Dwarf(..) => 0,
        };
        SectionFlags::Nos {
            role: self.role(),
            flags,
        }
    }
}

/// セクションのリロケーションを回す。
#[derive(Debug)]
pub struct NosRelocationIterator<'data, 'file, R: ReadRef<'data> = &'data [u8]> {
    file: &'file NosFile<'data, R>,
    index: u64,
    end: u64,
}

/// x86-64 のリロケーションの、形式に依らない表し方（種類、書き方、書く bit の数）。
fn relocation_generic(kind: u32) -> (RelocationKind, RelocationEncoding, u8) {
    match kind {
        nos::NOS_X86_64_ABS64 => (RelocationKind::Absolute, RelocationEncoding::Generic, 64),
        nos::NOS_X86_64_ABS32 => (RelocationKind::Absolute, RelocationEncoding::Generic, 32),
        nos::NOS_X86_64_ABS32S => (RelocationKind::Absolute, RelocationEncoding::X86Signed, 32),
        nos::NOS_X86_64_PC32 => (RelocationKind::Relative, RelocationEncoding::Generic, 32),
        nos::NOS_X86_64_PC64 => (RelocationKind::Relative, RelocationEncoding::Generic, 64),
        nos::NOS_X86_64_BRANCH32 => (
            RelocationKind::PltRelative,
            RelocationEncoding::X86Branch,
            32,
        ),
        nos::NOS_X86_64_SLOT32 => (RelocationKind::GotRelative, RelocationEncoding::Generic, 32),
        nos::NOS_X86_64_SLOT32_LOAD => (
            RelocationKind::GotRelative,
            RelocationEncoding::X86RipRelativeMovq,
            32,
        ),
        nos::NOS_X86_64_SECTION32 => (
            RelocationKind::SectionOffset,
            RelocationEncoding::Generic,
            32,
        ),
        nos::NOS_X86_64_SECTION64 => (
            RelocationKind::SectionOffset,
            RelocationEncoding::Generic,
            64,
        ),
        nos::NOS_X86_64_IMAGE64 => (RelocationKind::ImageOffset, RelocationEncoding::Generic, 64),
        nos::NOS_X86_64_TLS_CALL => (RelocationKind::Unknown, RelocationEncoding::Generic, 0),
        nos::NOS_X86_64_TLS_OFFSET64 => (RelocationKind::Unknown, RelocationEncoding::Generic, 64),
        _ => (RelocationKind::Unknown, RelocationEncoding::Generic, 32),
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
            .entry::<nos::Relocation, _>(self.file.data, self.index)
            .ok()?;
        self.index += 1;
        let kind = relocation.kind.get(LE);
        let (generic, encoding, size) = relocation_generic(kind);
        Some((
            relocation.offset.get(LE),
            Relocation {
                kind: generic,
                encoding,
                size,
                target: RelocationTarget::Symbol(SymbolIndex(relocation.symbol.get(LE) as usize)),
                subtractor: None,
                addend: relocation.addend.get(LE),
                implicit_addend: false,
                flags: RelocationFlags::Nos { kind },
            },
        ))
    }
}

/// グループ（COMDAT）を回す。
#[derive(Debug)]
pub struct NosComdatIterator<'data, 'file, R: ReadRef<'data> = &'data [u8]> {
    file: &'file NosFile<'data, R>,
    index: u64,
}

impl<'data, 'file, R: ReadRef<'data>> Iterator for NosComdatIterator<'data, 'file, R> {
    type Item = NosComdat<'data, 'file, R>;

    fn next(&mut self) -> Option<Self::Item> {
        let group = self
            .file
            .groups
            .entry::<nos::Group, _>(self.file.data, self.index)
            .ok()?;
        self.index += 1;
        Some(NosComdat {
            file: self.file,
            number: self.index as u32,
            group,
        })
    }
}

/// グループ（`NOS_GROUP_FIRST`：リンカーは最初に読んだ一つだけを残す）。
#[derive(Debug)]
pub struct NosComdat<'data, 'file, R: ReadRef<'data> = &'data [u8]> {
    file: &'file NosFile<'data, R>,
    /// GROUPS の番号 + 1（セクションの `group` の値）。
    number: u32,
    group: &'data nos::Group,
}

impl<'data, 'file, R: ReadRef<'data>> read::private::Sealed for NosComdat<'data, 'file, R> {}

impl<'data, 'file, R: ReadRef<'data>> ObjectComdat<'data> for NosComdat<'data, 'file, R> {
    type SectionIterator = NosComdatSectionIterator<'data, 'file, R>;

    fn kind(&self) -> ComdatKind {
        ComdatKind::Any
    }

    fn symbol(&self) -> SymbolIndex {
        SymbolIndex(self.group.symbol.get(LE) as usize)
    }

    fn name_bytes(&self) -> Result<&'data [u8]> {
        self.file.symbol_at(self.symbol())?.name_bytes()
    }

    fn name(&self) -> Result<&'data str> {
        str::from_utf8(self.name_bytes()?)
            .map_err(|_| Error(".NOS のグループの名前が UTF-8 でない"))
    }

    fn sections(&self) -> NosComdatSectionIterator<'data, 'file, R> {
        NosComdatSectionIterator {
            file: self.file,
            number: self.number,
            next: 0,
        }
    }
}

/// グループのセクションを回す。
#[derive(Debug)]
pub struct NosComdatSectionIterator<'data, 'file, R: ReadRef<'data> = &'data [u8]> {
    file: &'file NosFile<'data, R>,
    number: u32,
    next: u64,
}

impl<'data, 'file, R: ReadRef<'data>> Iterator for NosComdatSectionIterator<'data, 'file, R> {
    type Item = SectionIndex;

    fn next(&mut self) -> Option<SectionIndex> {
        while self.next < self.file.sections.count() {
            let i = self.next;
            self.next += 1;
            let section = self
                .file
                .sections
                .entry::<nos::Section, _>(self.file.data, i)
                .ok()?;
            if section.group.get(LE) == self.number {
                return Some(SectionIndex(i as usize + 1));
            }
        }
        None
    }
}

/// シンボルの一覧：オブジェクトの SYMBOLS か、イメージの関数名。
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
enum SymbolSource<'data> {
    Object(&'data nos::Symbol),
    Name(&'data nos::Name),
}

/// オブジェクトのシンボルか、イメージの関数名。
#[derive(Debug, Clone, Copy)]
pub struct NosSymbol<'data, 'file, R: ReadRef<'data> = &'data [u8]> {
    file: &'file NosFile<'data, R>,
    index: SymbolIndex,
    source: SymbolSource<'data>,
}

impl<'data, 'file, R: ReadRef<'data>> read::private::Sealed for NosSymbol<'data, 'file, R> {}

impl<'data, 'file, R: ReadRef<'data>> ObjectSymbol<'data> for NosSymbol<'data, 'file, R> {
    fn index(&self) -> SymbolIndex {
        self.index
    }

    fn name_bytes(&self) -> Result<&'data [u8]> {
        match self.source {
            SymbolSource::Object(symbol) => self
                .file
                .strings
                .string(self.file.data, symbol.name.get(LE)),
            SymbolSource::Name(name) => self
                .file
                .name_strings
                .string(self.file.data, name.name.get(LE)),
        }
    }

    fn name(&self) -> Result<&'data str> {
        str::from_utf8(self.name_bytes()?)
            .map_err(|_| Error(".NOS のシンボルの名前が UTF-8 でない"))
    }

    fn address(&self) -> u64 {
        match self.source {
            SymbolSource::Object(symbol) => symbol.value.get(LE),
            SymbolSource::Name(name) => name.start.get(LE),
        }
    }

    fn size(&self) -> u64 {
        match self.source {
            SymbolSource::Object(symbol) => symbol.size.get(LE),
            SymbolSource::Name(name) => name.bytes.get(LE),
        }
    }

    fn kind(&self) -> SymbolKind {
        match self.source {
            SymbolSource::Object(symbol) => match symbol.kind {
                nos::NOS_SYMBOL_FUNCTION => SymbolKind::Text,
                nos::NOS_SYMBOL_DATA => SymbolKind::Data,
                nos::NOS_SYMBOL_TLS => SymbolKind::Tls,
                nos::NOS_SYMBOL_SECTION => SymbolKind::Section,
                nos::NOS_SYMBOL_FILE => SymbolKind::File,
                _ => SymbolKind::Unknown,
            },
            SymbolSource::Name(_) => SymbolKind::Text,
        }
    }

    fn section(&self) -> SymbolSection {
        match self.source {
            SymbolSource::Object(symbol) => match symbol.section.get(LE) {
                nos::NOS_SYMBOL_UNDEFINED => SymbolSection::Undefined,
                nos::NOS_SYMBOL_ABSOLUTE => SymbolSection::Absolute,
                section => SymbolSection::Section(SectionIndex(section as usize)),
            },
            SymbolSource::Name(_) => SymbolSection::Unknown,
        }
    }

    fn is_undefined(&self) -> bool {
        match self.source {
            SymbolSource::Object(symbol) => symbol.section.get(LE) == nos::NOS_SYMBOL_UNDEFINED,
            SymbolSource::Name(_) => false,
        }
    }

    fn is_definition(&self) -> bool {
        match self.source {
            SymbolSource::Object(symbol) => {
                symbol.section.get(LE) != nos::NOS_SYMBOL_UNDEFINED
                    && symbol.kind != nos::NOS_SYMBOL_SECTION
                    && symbol.kind != nos::NOS_SYMBOL_FILE
            }
            SymbolSource::Name(_) => true,
        }
    }

    fn is_common(&self) -> bool {
        false
    }

    fn is_weak(&self) -> bool {
        match self.source {
            SymbolSource::Object(symbol) => symbol.binding == nos::NOS_BINDING_WEAK,
            SymbolSource::Name(_) => false,
        }
    }

    fn scope(&self) -> SymbolScope {
        match self.source {
            SymbolSource::Object(symbol) => {
                if symbol.binding == nos::NOS_BINDING_LOCAL {
                    SymbolScope::Compilation
                } else if symbol.section.get(LE) == nos::NOS_SYMBOL_UNDEFINED {
                    SymbolScope::Unknown
                } else if symbol.visibility == nos::NOS_VISIBILITY_EXPORTABLE {
                    SymbolScope::Dynamic
                } else {
                    SymbolScope::Linkage
                }
            }
            SymbolSource::Name(_) => SymbolScope::Compilation,
        }
    }

    fn is_global(&self) -> bool {
        match self.source {
            SymbolSource::Object(symbol) => symbol.binding != nos::NOS_BINDING_LOCAL,
            SymbolSource::Name(_) => false,
        }
    }

    fn is_local(&self) -> bool {
        !self.is_global()
    }

    fn flags(&self) -> SymbolFlags<SectionIndex, SymbolIndex> {
        SymbolFlags::None
    }
}
