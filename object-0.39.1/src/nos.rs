//! .NOS（Nocturne の実行ファイル形式）の定義。
//!
//! 形の定義は Nocturne の `common/nos.h` にあり、規則と理由は `docs/nos.md` にある。ここはその定数と構造体を Rust で
//! 持ち、数値は little endian。ヘッダーと配列の要素は後ろにフィールドを足して大きくなる（拡張の規則）：読む側は記録された大きさで
//! 進み、ここにある分だけを読む。

#![allow(missing_docs)]

use crate::endian::{LittleEndian as LE, I64, U32, U64};
use crate::pod::Pod;

/// ファイルの先頭 8 byte。
pub const NOS_MAGIC: [u8; 8] = [0x89, b'N', b'O', b'S', 0x0D, 0x0A, 0x00, 0x0A];
pub const NOS_FORMAT: u32 = 1;

pub const NOS_KIND_OBJECT: u32 = 1;
pub const NOS_KIND_ARCHIVE: u32 = 2;
pub const NOS_KIND_PROGRAM: u32 = 3;
pub const NOS_KIND_LIBRARY: u32 = 4;
pub const NOS_KIND_DRIVER: u32 = 5;
pub const NOS_KIND_KERNEL: u32 = 6;

pub const NOS_MACHINE_X86_64: u32 = 1;

/// コンテナのヘッダー（`struct nos_file`）。
#[derive(Debug, Clone, Copy)]
#[repr(C)]
pub struct FileHeader {
    pub magic: [u8; 8],
    pub format: U32<LE>,
    pub kind: U32<LE>,
    pub head_bytes: U32<LE>,
    pub slice_count: U32<LE>,
    pub slice_bytes: U32<LE>,
    pub table_count: U32<LE>,
    pub table_bytes: U32<LE>,
    pub reserved: U32<LE>,
    pub slices: U64<LE>,
    pub tables: U64<LE>,
}

/// スライス（`struct nos_slice`）：一つのアーキテクチャのイメージかオブジェクト。中のオフセットはスライスの先頭から。
#[derive(Debug, Clone, Copy)]
#[repr(C)]
pub struct Slice {
    pub machine: U32<LE>,
    pub reserved: U32<LE>,
    pub offset: U64<LE>,
    pub bytes: U64<LE>,
    pub head: U64<LE>,
}

pub const NOS_TABLE_CRITICAL: u32 = 0x1;
pub const NOS_TABLE_DETACHED: u32 = 0x2;

/// テーブルの記述（`struct nos_table`）。
#[derive(Debug, Clone, Copy)]
#[repr(C)]
pub struct Table {
    pub kind: U32<LE>,
    pub flags: U32<LE>,
    pub entry_bytes: U32<LE>,
    pub reserved: U32<LE>,
    pub offset: U64<LE>,
    pub bytes: U64<LE>,
}

// ---- イメージのスライス ----

pub const NOS_HASH_SHA256: u32 = 1;

/// `struct nos_range`。
#[derive(Debug, Clone, Copy)]
#[repr(C)]
pub struct Range {
    pub address: U64<LE>,
    pub bytes: U64<LE>,
}

/// イメージのヘッダー（`struct nos_image`）。
#[derive(Debug, Clone, Copy)]
#[repr(C)]
pub struct Image {
    pub head_bytes: U32<LE>,
    pub page_shift: U32<LE>,
    pub region_count: U32<LE>,
    pub region_bytes: U32<LE>,
    pub table_count: U32<LE>,
    pub table_bytes: U32<LE>,
    pub feature_count: U32<LE>,
    pub hash_kind: U32<LE>,
    pub hash: [u8; 64],
    pub features: U64<LE>,
    pub regions: U64<LE>,
    pub tables: U64<LE>,
    pub align: U64<LE>,
    pub span: U64<LE>,
    pub entry: U64<LE>,
    pub init: Range,
    pub fini: Range,
    pub tls: Range,
    pub tls_bytes: U64<LE>,
    pub tls_align: U64<LE>,
    /// 巻き戻しの記録 `struct nos_unwind[]`（`Unwind`）。`start` の昇順で重ならない。CONSTANT の中で 8 に揃う。
    pub unwind: Range,
}

// ---- 巻き戻しの記録（Nocturne の docs/nocturne-native-abi.md の §0「巻き戻しの表と例外」）----
//
// 欄はどれも 64 bit で、記録と言語の表は 8 に揃う。オフセットはイメージのベースから。

/// `Unwind::frame` の bit 0：F の基準は `rbp`（0 なら `rsp`）。
pub const NOS_UNWIND_FRAME_RBP: u64 = 0x1;
/// `Unwind::frame` の bit 63〜3：基準に足す値（8 の倍数）。bit 2〜1 は 0。
pub const NOS_UNWIND_FRAME_OFFSET: u64 = 0xFFFF_FFFF_FFFF_FFF8;
/// 保たれるレジスター（`rbx`、`rbp`、`r12`〜`r15`）の数。
pub const NOS_UNWIND_SAVED: usize = 6;

/// `struct nos_unwind`（80 byte）：アドレスの範囲ごとの、一つのフレームの戻し方。
#[derive(Debug, Clone, Copy)]
#[repr(C)]
pub struct Unwind {
    /// 範囲の先頭。
    pub start: U64<LE>,
    /// 範囲の長さ（byte）。0 でない。
    pub length: U64<LE>,
    /// フレームの上端 F の求め方（`NOS_UNWIND_FRAME_*`）。
    pub frame: U64<LE>,
    /// `rbx`、`rbp`、`r12`、`r13`、`r14`、`r15` の順。0 は保存していない。n（2 以上）は `[F - 8n]` に保存してある。
    pub saved: [U64<LE>; NOS_UNWIND_SAVED],
    /// `UnwindLanguage` の場所。0 は、片付けも捕捉も無い。
    pub language: U64<LE>,
}

/// `struct nos_unwind_language`（56 byte）：言語の表（関数ごと）。
#[derive(Debug, Clone, Copy)]
#[repr(C)]
pub struct UnwindLanguage {
    /// 型を照らす関数のアドレスを持つ 8 byte の欄の場所。0 は、型を見る捕捉が無い。
    pub handler: U64<LE>,
    /// `UnwindSite[site_count]`。`start` の昇順で重ならない。
    pub sites: U64<LE>,
    pub site_count: U64<LE>,
    /// `UnwindAction[action_count]`。
    pub actions: U64<LE>,
    pub action_count: U64<LE>,
    /// `u64[type_count]`：型の情報のアドレスを持つ 8 byte の欄の場所。0 はどの型も捕まえる。
    pub types: U64<LE>,
    pub type_count: U64<LE>,
}

/// `struct nos_unwind_site`（32 byte）：呼び出しの命令の範囲から、着地の場所へ。
#[derive(Debug, Clone, Copy)]
#[repr(C)]
pub struct UnwindSite {
    pub start: U64<LE>,
    pub length: U64<LE>,
    /// 着地の場所。0 は着地なし（巻き戻しを続ける）。
    pub landing: U64<LE>,
    /// 0 は片付けだけ。n は `actions[n - 1]` から始まる鎖。
    pub action: U64<LE>,
}

/// `struct nos_unwind_action`（16 byte）。
#[derive(Debug, Clone, Copy)]
#[repr(C)]
pub struct UnwindAction {
    /// 0 は片付け。n は `types[n - 1]` の型を捕まえる。
    pub type_: U64<LE>,
    /// 鎖の次（n は `actions[n - 1]`）。0 は終わり。
    pub next: U64<LE>,
}

const _: () = assert!(core::mem::size_of::<Image>() == 224);
const _: () = assert!(core::mem::size_of::<Unwind>() == 80);
const _: () = assert!(core::mem::size_of::<UnwindLanguage>() == 56);
const _: () = assert!(core::mem::size_of::<UnwindSite>() == 32);
const _: () = assert!(core::mem::size_of::<UnwindAction>() == 16);

pub const NOS_REGION_CODE: u32 = 1;
pub const NOS_REGION_CONSTANT: u32 = 2;
pub const NOS_REGION_RELOCATED: u32 = 3;
pub const NOS_REGION_DATA: u32 = 4;

/// `struct nos_region`。
#[derive(Debug, Clone, Copy)]
#[repr(C)]
pub struct Region {
    pub kind: U32<LE>,
    pub flags: U32<LE>,
    pub address: U64<LE>,
    pub memory_bytes: U64<LE>,
    pub file_offset: U64<LE>,
    pub file_bytes: U64<LE>,
}

pub const NOS_IMAGE_STRINGS: u32 = 1;
pub const NOS_IMAGE_RELOCATIONS: u32 = 2;
pub const NOS_IMAGE_RELOCATION_DATA: u32 = 3;
pub const NOS_IMAGE_REQUIRES: u32 = 4;
pub const NOS_IMAGE_IMPORTS: u32 = 5;
pub const NOS_IMAGE_PROVIDES: u32 = 6;
pub const NOS_IMAGE_EXPORTS: u32 = 7;
pub const NOS_IMAGE_DRIVER: u32 = 8;
pub const NOS_IMAGE_RULES: u32 = 9;
pub const NOS_IMAGE_KERNEL: u32 = 10;
pub const NOS_IMAGE_NAMES: u32 = 11;
pub const NOS_IMAGE_NAME_STRINGS: u32 = 12;
pub const NOS_IMAGE_BLOBS: u32 = 13;
pub const NOS_IMAGE_BLOB_DATA: u32 = 14;
pub const NOS_IMAGE_FORWARDS: u32 = 15;
pub const NOS_IMAGE_REPLACEMENTS: u32 = 16;
pub const NOS_IMAGE_TLS_ARGUMENTS: u32 = 17;
/// DETACHED。`struct nos_stack_size`。
pub const NOS_IMAGE_STACK_SIZES: u32 = 18;
/// DWARF の部分のテーブルは `NOS_IMAGE_DWARF` + `NOS_DWARF_*`。
pub const NOS_IMAGE_DWARF: u32 = 0x100;

pub const NOS_DWARF_INFO: u32 = 1;
pub const NOS_DWARF_PUBTYPES: u32 = 18;

/// DWARF の部分の名前（DWARF 5 の 7.1 の名前から `.debug_` を除いたもの）。番号は `NOS_DWARF_*`。
pub const NOS_DWARF_NAMES: [&str; 18] = [
    "info",
    "abbrev",
    "line",
    "line_str",
    "str",
    "str_offsets",
    "addr",
    "rnglists",
    "loclists",
    "aranges",
    "names",
    "frame",
    "macro",
    "ranges",
    "loc",
    "types",
    "pubnames",
    "pubtypes",
];

/// `.debug_<部分>` の名前の DWARF の部分の番号。
pub fn dwarf_part_from_section_name(name: &[u8]) -> Option<u32> {
    let part = name.strip_prefix(b".debug_")?;
    NOS_DWARF_NAMES
        .iter()
        .position(|known| known.as_bytes() == part)
        .map(|index| index as u32 + 1)
}

/// 構造体の最初の大きさ（`NOS_MIN_*`）。読む側はこれより小さい要素を拒み、知る大きさに足りない後ろの欄は 0 と読む。
pub const NOS_MIN_PROVIDER: u64 = 16;
pub const NOS_MIN_IMPORT: u64 = 24;
pub const NOS_MIN_EXPORT: u64 = 16;
pub const NOS_MIN_FORWARD: u64 = 16;
pub const NOS_MIN_REPLACEMENT: u64 = 16;
pub const NOS_MIN_TLS_ARGUMENT: u64 = 16;
pub const NOS_MIN_STACK_SIZE: u64 = 16;
pub const NOS_MIN_CONTRACT_SYMBOL: u64 = 16;

/// プロバイダーの旗（`PROVIDES` の `flags`）。
pub const NOS_PROVIDER_PROCESS: u32 = 0x1;
pub const NOS_PROVIDER_SINGLE: u32 = 0x2;

/// `struct nos_provider`。
#[derive(Debug, Clone, Copy, Default)]
#[repr(C)]
pub struct Provider {
    pub name: U32<LE>,
    pub major: U32<LE>,
    pub minor: U32<LE>,
    pub flags: U32<LE>,
    pub built: U32<LE>,
    pub reserved: U32<LE>,
}

/// インポートの旗。
pub const NOS_IMPORT_WEAK: u32 = 0x1;
/// `provider` は自分の `PROVIDES` の番号。
pub const NOS_IMPORT_OWN: u32 = 0x2;

/// `struct nos_import`。
#[derive(Debug, Clone, Copy, Default)]
#[repr(C)]
pub struct Import {
    pub slot: U64<LE>,
    pub addend: I64<LE>,
    pub provider: U32<LE>,
    pub name: U32<LE>,
    pub flags: U32<LE>,
    pub reserved: U32<LE>,
}

/// エクスポートの旗。
pub const NOS_EXPORT_REPLACEABLE: u32 = 0x1;
pub const NOS_EXPORT_EXCLUSIVE: u32 = 0x2;

/// `struct nos_export`。
#[derive(Debug, Clone, Copy, Default)]
#[repr(C)]
pub struct Export {
    pub address: U64<LE>,
    pub provider: U32<LE>,
    pub name: U32<LE>,
    pub since: U32<LE>,
    pub flags: U32<LE>,
}

/// `struct nos_forward`：転送のエクスポート。
#[derive(Debug, Clone, Copy, Default)]
#[repr(C)]
pub struct Forward {
    pub provider: U32<LE>,
    pub name: U32<LE>,
    pub target: U32<LE>,
    pub since: U32<LE>,
}

/// `struct nos_replacement`。
#[derive(Debug, Clone, Copy, Default)]
#[repr(C)]
pub struct Replacement {
    pub address: U64<LE>,
    pub provider: U32<LE>,
    pub name: U32<LE>,
}

/// `struct nos_tls_argument`。
#[derive(Debug, Clone, Copy, Default)]
#[repr(C)]
pub struct TlsArgument {
    pub slot: U64<LE>,
    pub offset: U64<LE>,
}

/// `struct nos_name`。
#[derive(Debug, Clone, Copy)]
#[repr(C)]
pub struct Name {
    pub start: U64<LE>,
    pub bytes: U64<LE>,
    pub name: U32<LE>,
    pub flags: U32<LE>,
}

/// `struct nos_stack_size`。
#[derive(Debug, Clone, Copy)]
#[repr(C)]
pub struct StackSize {
    pub address: U64<LE>,
    pub bytes: U64<LE>,
}

/// `struct nos_blob`。
#[derive(Debug, Clone, Copy)]
#[repr(C)]
pub struct Blob {
    pub name: U32<LE>,
    pub flags: U32<LE>,
    pub offset: U64<LE>,
    pub bytes: U64<LE>,
}

// ---- オブジェクトのスライス ----

/// オブジェクトのヘッダー（`struct nos_object`）。
#[derive(Debug, Clone, Copy)]
#[repr(C)]
pub struct ObjectHeader {
    pub head_bytes: U32<LE>,
    pub table_count: U32<LE>,
    pub table_bytes: U32<LE>,
    pub feature_count: U32<LE>,
    pub features: U64<LE>,
    pub tables: U64<LE>,
}

pub const NOS_OBJECT_STRINGS: u32 = 1;
pub const NOS_OBJECT_SECTIONS: u32 = 2;
pub const NOS_OBJECT_SYMBOLS: u32 = 3;
pub const NOS_OBJECT_RELOCATIONS: u32 = 4;
pub const NOS_OBJECT_GROUPS: u32 = 5;
/// `struct nos_contract_symbol`。CRITICAL でない。
pub const NOS_OBJECT_CONTRACT_SYMBOLS: u32 = 6;

pub const NOS_ROLE_CODE: u32 = 1;
pub const NOS_ROLE_CONSTANT: u32 = 2;
pub const NOS_ROLE_DATA: u32 = 3;
pub const NOS_ROLE_ZERO: u32 = 4;
pub const NOS_ROLE_TLS_DATA: u32 = 5;
pub const NOS_ROLE_TLS_ZERO: u32 = 6;
pub const NOS_ROLE_INIT: u32 = 7;
pub const NOS_ROLE_FINI: u32 = 8;
/// 巻き戻しの記録 `Unwind` の並び。リンカーが集めて CONSTANT に置く。リロケーションは `NOS_X86_64_IMAGE64` だけ。
pub const NOS_ROLE_UNWIND: u32 = 9;
pub const NOS_ROLE_DEBUG: u32 = 10;
pub const NOS_ROLE_DECLARATION: u32 = 11;
pub const NOS_ROLE_BLOB: u32 = 12;
/// 関数の固定のフレームの大きさの記録。マップしない。
pub const NOS_ROLE_STACK_SIZES: u32 = 13;

pub const NOS_SECTION_RETAIN: u32 = 0x1;
pub const NOS_SECTION_MERGE: u32 = 0x2;
pub const NOS_SECTION_STRINGS: u32 = 0x4;

pub const NOS_PRIORITY_DEFAULT: u32 = 65535;

/// `struct nos_section`。
#[derive(Debug, Clone, Copy)]
#[repr(C)]
pub struct Section {
    pub name: U32<LE>,
    pub role: U32<LE>,
    pub align_shift: U32<LE>,
    pub flags: U32<LE>,
    pub group: U32<LE>,
    pub parent: U32<LE>,
    pub entry_bytes: U32<LE>,
    pub priority: U32<LE>,
    pub dwarf_part: U32<LE>,
    pub reserved: U32<LE>,
    pub offset: U64<LE>,
    pub bytes: U64<LE>,
    pub relocation_first: U64<LE>,
    pub relocation_count: U64<LE>,
}

pub const NOS_SYMBOL_UNDEFINED: u32 = 0;
pub const NOS_SYMBOL_ABSOLUTE: u32 = 0xFFFF_FFFF;

pub const NOS_BINDING_LOCAL: u8 = 1;
pub const NOS_BINDING_GLOBAL: u8 = 2;
pub const NOS_BINDING_WEAK: u8 = 3;

pub const NOS_SYMBOL_NONE: u8 = 0;
pub const NOS_SYMBOL_FUNCTION: u8 = 1;
pub const NOS_SYMBOL_DATA: u8 = 2;
pub const NOS_SYMBOL_TLS: u8 = 3;
pub const NOS_SYMBOL_SECTION: u8 = 4;
pub const NOS_SYMBOL_FILE: u8 = 5;

pub const NOS_VISIBILITY_IMAGE: u8 = 1;
pub const NOS_VISIBILITY_EXPORTABLE: u8 = 2;

/// `struct nos_symbol`。
#[derive(Debug, Clone, Copy)]
#[repr(C)]
pub struct Symbol {
    pub name: U32<LE>,
    pub section: U32<LE>,
    pub value: U64<LE>,
    pub size: U64<LE>,
    pub binding: u8,
    pub kind: u8,
    pub visibility: u8,
    pub flags: u8,
    pub reserved: U32<LE>,
}

/// `struct nos_relocation`。
#[derive(Debug, Clone, Copy)]
#[repr(C)]
pub struct Relocation {
    pub offset: U64<LE>,
    pub addend: I64<LE>,
    pub kind: U32<LE>,
    pub symbol: U32<LE>,
}

pub const NOS_GROUP_FIRST: u32 = 1;

/// `struct nos_contract_symbol`：契約の宣言への未定義のシンボルの参照。
#[derive(Debug, Clone, Copy)]
#[repr(C)]
pub struct ContractSymbol {
    pub symbol: U32<LE>,
    pub provider: U32<LE>,
    pub major: U32<LE>,
    pub since: U32<LE>,
}

/// `struct nos_group`。
#[derive(Debug, Clone, Copy)]
#[repr(C)]
pub struct Group {
    pub symbol: U32<LE>,
    pub rule: U32<LE>,
}

pub const NOS_X86_64_ABS64: u32 = 1;
pub const NOS_X86_64_ABS32: u32 = 2;
pub const NOS_X86_64_ABS32S: u32 = 3;
pub const NOS_X86_64_PC32: u32 = 4;
pub const NOS_X86_64_PC64: u32 = 5;
pub const NOS_X86_64_BRANCH32: u32 = 6;
pub const NOS_X86_64_SLOT32: u32 = 7;
pub const NOS_X86_64_SLOT32_LOAD: u32 = 8;
pub const NOS_X86_64_TP32: u32 = 9;
pub const NOS_X86_64_TP_SLOT32: u32 = 10;
pub const NOS_X86_64_TLS_DESCRIPTOR32: u32 = 11;
pub const NOS_X86_64_TLS_CALL: u32 = 12;
pub const NOS_X86_64_TLS_OFFSET32: u32 = 13;
pub const NOS_X86_64_TLS_OFFSET64: u32 = 14;
pub const NOS_X86_64_SECTION32: u32 = 15;
pub const NOS_X86_64_SECTION64: u32 = 16;
pub const NOS_X86_64_SLOT32_BRANCH: u32 = 17;
/// S + A - B（B はイメージのベース）を 64 bit で。巻き戻しの表の場所の欄。
pub const NOS_X86_64_IMAGE64: u32 = 18;

// ---- アーカイブのスライス ----

/// アーカイブのヘッダー（`struct nos_archive`）。
#[derive(Debug, Clone, Copy)]
#[repr(C)]
pub struct ArchiveHeader {
    pub head_bytes: U32<LE>,
    pub table_count: U32<LE>,
    pub table_bytes: U32<LE>,
    pub reserved: U32<LE>,
    pub tables: U64<LE>,
}

pub const NOS_ARCHIVE_STRINGS: u32 = 1;
pub const NOS_ARCHIVE_MEMBERS: u32 = 2;
pub const NOS_ARCHIVE_SYMBOLS: u32 = 3;

pub const NOS_MEMBER_OBJECT: u32 = 1;
pub const NOS_MEMBER_DATA: u32 = 2;

/// `struct nos_member`：完全な .NOS のオブジェクトか、ツール用のデータ。
#[derive(Debug, Clone, Copy)]
#[repr(C)]
pub struct Member {
    pub name: U32<LE>,
    pub kind: U32<LE>,
    pub offset: U64<LE>,
    pub bytes: U64<LE>,
}

/// `struct nos_archive_symbol`：名前の byte の昇順の索引。
#[derive(Debug, Clone, Copy)]
#[repr(C)]
pub struct ArchiveSymbol {
    pub name: U32<LE>,
    pub member: U32<LE>,
}

// ---- 宣言 ----

pub const NOS_SECTION_REQUIRES: &str = "nos.requires";
pub const NOS_SECTION_PROVIDES: &str = "nos.provides";
pub const NOS_SECTION_DRIVER: &str = "nos.driver";
pub const NOS_SECTION_RULES: &str = "nos.rules";
pub const NOS_SECTION_KERNEL: &str = "nos.kernel";

/// `nos.requires` と `nos.provides` のレコードの頭（`struct nos_provider_record`）。NUL 終端の名前が続き、レコードは
/// 8 byte に揃う。`nos.provides` のレコードは、名前の NUL の後ろの、レコードの先頭から 4 に揃えた位置に u32 の旗
/// （`NOS_PROVIDER_*`）を持つ（`bytes` がそこまで届かなければ 0）。
#[derive(Debug, Clone, Copy)]
#[repr(C)]
pub struct ProviderRecord {
    pub bytes: U32<LE>,
    pub major: U32<LE>,
    pub minor: U32<LE>,
}

unsafe_impl_pod!(
    FileHeader,
    Slice,
    Table,
    Range,
    Image,
    Region,
    Provider,
    Import,
    Export,
    Forward,
    Replacement,
    TlsArgument,
    Name,
    StackSize,
    Blob,
    ObjectHeader,
    Section,
    Symbol,
    Relocation,
    Group,
    ContractSymbol,
    ArchiveHeader,
    Member,
    ArchiveSymbol,
    ProviderRecord,
    Unwind,
    UnwindLanguage,
    UnwindSite,
    UnwindAction,
);

/// `data` の先頭が .NOS のファイルなら、その種類（`NOS_KIND_*`）。
pub fn file_kind(data: &[u8]) -> Option<u32> {
    if data.len() < 16 || data[..8] != NOS_MAGIC {
        return None;
    }
    Some(u32::from_le_bytes([data[12], data[13], data[14], data[15]]))
}

/// アーキテクチャのスライスのマシン（`NOS_MACHINE_*`）。.NOS に無いアーキテクチャは `None`。
pub fn machine(architecture: crate::Architecture) -> Option<u32> {
    match architecture {
        crate::Architecture::X86_64 => Some(NOS_MACHINE_X86_64),
        _ => None,
    }
}

/// スライスが一つのコンテナ（オブジェクトとアーカイブ）：ヘッダー、スライスの配列、8 に揃えたスライス。
/// `machine` はスライスの中身のマシン（`NOS_MACHINE_*`）。
#[cfg(any(feature = "read_core", feature = "write_core"))]
pub fn write_container(kind: u32, machine: u32, slice: &[u8]) -> alloc::vec::Vec<u8> {
    let head = core::mem::size_of::<FileHeader>();
    let slices_at = head.next_multiple_of(8);
    let slice_at = (slices_at + core::mem::size_of::<Slice>()).next_multiple_of(8);
    let mut file = alloc::vec::Vec::with_capacity(slice_at + slice.len());
    let header = FileHeader {
        magic: NOS_MAGIC,
        format: U32::new(LE, NOS_FORMAT),
        kind: U32::new(LE, kind),
        head_bytes: U32::new(LE, head as u32),
        slice_count: U32::new(LE, 1),
        slice_bytes: U32::new(LE, core::mem::size_of::<Slice>() as u32),
        table_count: U32::new(LE, 0),
        table_bytes: U32::new(LE, core::mem::size_of::<Table>() as u32),
        reserved: U32::new(LE, 0),
        slices: U64::new(LE, slices_at as u64),
        tables: U64::new(LE, 0),
    };
    file.extend_from_slice(crate::pod::bytes_of(&header));
    file.resize(slices_at, 0);
    let descriptor = Slice {
        machine: U32::new(LE, machine),
        reserved: U32::new(LE, 0),
        offset: U64::new(LE, slice_at as u64),
        bytes: U64::new(LE, slice.len() as u64),
        head: U64::new(LE, 0),
    };
    file.extend_from_slice(crate::pod::bytes_of(&descriptor));
    file.resize(slice_at, 0);
    file.extend_from_slice(slice);
    file
}
