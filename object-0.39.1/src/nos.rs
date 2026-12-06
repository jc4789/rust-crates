//! NOS（Nocturne の実行ファイル形式）の定義。
//!
//! 形の定義は Nocturne の `common/nos.h` にあり、規則と理由は `docs/nos.md` にある。欄は全部 64 bit（little endian）。
//! 頭と表の項は後ろに欄を足して広げる：読む側は記録された大きさで進み、知っている分だけを読む。

#![allow(missing_docs)]

use crate::endian::{LittleEndian as LE, I64, U64};
use crate::pod::Pod;

/// ファイルの先頭の 8 byte：`89 'N' 'O' 'S' 0D 0A 00 0A`。
pub const NOS_MAGIC: [u8; 8] = [0x89, b'N', b'O', b'S', 0x0D, 0x0A, 0x00, 0x0A];
pub const NOS_MAGIC_U64: u64 = 0x0A00_0A0D_534F_4E89;
/// 添字が無い。`architecture` では全部のアーキテクチャーに共通。
pub const NOS_NO_INDEX: u64 = 0xFFFF_FFFF_FFFF_FFFF;

// ---- ファイルの種類（docs/nos.md の 2 章） ----

pub const NOS_KIND_PROGRAM: u64 = 1;
pub const NOS_KIND_LIBRARY: u64 = 2;
pub const NOS_KIND_DRIVER: u64 = 3;
pub const NOS_KIND_KERNEL: u64 = 4;
pub const NOS_KIND_OBJECT: u64 = 5;
pub const NOS_KIND_DEBUG: u64 = 6;

// ---- 頭と表の一覧（3.1） ----

/// `struct nos_head`（64 byte）。全部の種類のファイルが同じ形で始まる。
#[derive(Debug, Clone, Copy, Default)]
#[repr(C)]
pub struct Head {
    pub magic: [u8; 8],
    pub kind: U64<LE>,
    pub head_bytes: U64<LE>,
    pub name: U64<LE>,
    pub name_bytes: U64<LE>,
    pub tables: U64<LE>,
    pub table_count: U64<LE>,
    pub table_bytes: U64<LE>,
}

/// この種類を知らない読み手は、ファイルを断る。
pub const NOS_TABLE_REQUIRED: u64 = 1 << 0;

/// `struct nos_table`（48 byte）。
#[derive(Debug, Clone, Copy, Default)]
#[repr(C)]
pub struct Table {
    pub kind: U64<LE>,
    pub architecture: U64<LE>,
    pub offset: U64<LE>,
    pub bytes: U64<LE>,
    pub entry_bytes: U64<LE>,
    pub flags: U64<LE>,
}

// 表の種類（enum nos_table_kind）。番号は変えず、足すだけにする。
pub const NOS_TABLE_STRINGS: u64 = 1;
pub const NOS_TABLE_SHAPES: u64 = 2;
pub const NOS_TABLE_NAMES: u64 = 3;
pub const NOS_TABLE_ARCHITECTURES: u64 = 4;
pub const NOS_TABLE_REGIONS: u64 = 5;
pub const NOS_TABLE_ADDRESS_MAP: u64 = 6;
pub const NOS_TABLE_LIBRARIES: u64 = 7;
pub const NOS_TABLE_IMPORTS: u64 = 8;
pub const NOS_TABLE_EXPORTS: u64 = 9;
pub const NOS_TABLE_EXPORT_ADDRESSES: u64 = 10;
pub const NOS_TABLE_FORWARDS: u64 = 11;
pub const NOS_TABLE_PATHS: u64 = 12;
pub const NOS_TABLE_CHOICES: u64 = 13;
pub const NOS_TABLE_THREAD: u64 = 14;
pub const NOS_TABLE_CONSTRUCTORS: u64 = 15;
pub const NOS_TABLE_THREAD_CONSTRUCTORS: u64 = 16;
pub const NOS_TABLE_DESTRUCTORS: u64 = 17;
pub const NOS_TABLE_THREAD_DESTRUCTORS: u64 = 18;
pub const NOS_TABLE_LANGUAGES: u64 = 19;
pub const NOS_TABLE_UNWIND: u64 = 20;
pub const NOS_TABLE_UNWIND_DESCS: u64 = 21;
pub const NOS_TABLE_ATTACHED: u64 = 22;
pub const NOS_TABLE_DEBUG_ID: u64 = 23;
pub const NOS_TABLE_PROVENANCE: u64 = 24;
pub const NOS_TABLE_DRIVER: u64 = 25;
pub const NOS_TABLE_DRIVER_RULES: u64 = 26;
pub const NOS_TABLE_KERNEL: u64 = 27;
pub const NOS_TABLE_CHUNKS: u64 = 28;
pub const NOS_TABLE_SYMBOLS: u64 = 29;
pub const NOS_TABLE_RELOCATIONS: u64 = 30;
pub const NOS_TABLE_OBJECT_IMPORTS: u64 = 31;
pub const NOS_TABLE_OBJECT_PATHS: u64 = 32;
pub const NOS_TABLE_DEBUG_LINES: u64 = 33;
pub const NOS_TABLE_DEBUG_FUNCTIONS: u64 = 34;
pub const NOS_TABLE_DEBUG_INLINES: u64 = 35;
pub const NOS_TABLE_OBJECT_DEBUG_LINES: u64 = 36;
pub const NOS_TABLE_OBJECT_DEBUG_FUNCTIONS: u64 = 37;

// ---- 名前とアーキテクチャー（3.11） ----

/// `struct nos_name`（16 byte）。
#[derive(Debug, Clone, Copy, Default)]
#[repr(C)]
pub struct Name {
    pub name: U64<LE>,
    pub name_bytes: U64<LE>,
}

/// 間接の分岐の先の全部が、そのアーキテクチャーの着地の命令で始まる（x86-64 は ENDBR64）。
pub const NOS_ARCHITECTURE_BRANCH_TARGETS: u64 = 1 << 0;

/// `struct nos_architecture`（48 byte）。
#[derive(Debug, Clone, Copy, Default)]
#[repr(C)]
pub struct Architecture {
    pub name: U64<LE>,
    pub name_bytes: U64<LE>,
    pub entry: U64<LE>,
    pub flags: U64<LE>,
    pub feature_first: U64<LE>,
    pub feature_count: U64<LE>,
}

// ---- 領域と番地の補正（3.2、3.3） ----

pub const NOS_REGION_CODE: u64 = 1;
pub const NOS_REGION_CONSTANT: u64 = 2;
pub const NOS_REGION_BOUND: u64 = 3;
pub const NOS_REGION_DATA: u64 = 4;
pub const NOS_REGION_DATA_BOUND: u64 = 5;
pub const NOS_REGION_ZERO: u64 = 6;

/// `struct nos_region`（48 byte）。
#[derive(Debug, Clone, Copy, Default)]
#[repr(C)]
pub struct Region {
    pub kind: U64<LE>,
    pub architecture: U64<LE>,
    pub offset: U64<LE>,
    pub bytes: U64<LE>,
    pub align: U64<LE>,
    pub address_map: U64<LE>,
}

// ---- インポートとエクスポート（3.4、3.5） ----

/// `struct nos_library`（32 byte）。
#[derive(Debug, Clone, Copy, Default)]
#[repr(C)]
pub struct Library {
    pub name: U64<LE>,
    pub name_bytes: U64<LE>,
    pub import_first: U64<LE>,
    pub import_count: U64<LE>,
}

pub const NOS_IMPORT_OPTIONAL: u64 = 1 << 0;
pub const NOS_IMPORT_RELATIVE: u64 = 1 << 1;

/// `struct nos_import`（56 byte）。
#[derive(Debug, Clone, Copy, Default)]
#[repr(C)]
pub struct Import {
    pub name: U64<LE>,
    pub name_bytes: U64<LE>,
    pub shape: U64<LE>,
    pub shape_bytes: U64<LE>,
    pub word: U64<LE>,
    pub addend: I64<LE>,
    pub flags: U64<LE>,
}

pub const NOS_EXPORT_GATE: u64 = 1 << 0;

/// `struct nos_export`（40 byte）。
#[derive(Debug, Clone, Copy, Default)]
#[repr(C)]
pub struct Export {
    pub name: U64<LE>,
    pub name_bytes: U64<LE>,
    pub shape: U64<LE>,
    pub shape_bytes: U64<LE>,
    pub flags: U64<LE>,
}

pub const NOS_EXPORT_ADDRESS_WORD: u64 = 1 << 0;

/// `struct nos_export_address`（16 byte）。
#[derive(Debug, Clone, Copy, Default)]
#[repr(C)]
pub struct ExportAddress {
    pub offset: U64<LE>,
    pub flags: U64<LE>,
}

/// `struct nos_forward`（40 byte）。
#[derive(Debug, Clone, Copy, Default)]
#[repr(C)]
pub struct Forward {
    pub name: U64<LE>,
    pub name_bytes: U64<LE>,
    pub shape: U64<LE>,
    pub shape_bytes: U64<LE>,
    pub library: U64<LE>,
}

// 呼び出しの形の印（3.5）
pub const NOS_SHAPE_FN: u64 = 1;
pub const NOS_SHAPE_DATA: u64 = 2;

pub const NOS_SHAPE_FN_VARIADIC: u64 = 1 << 0;
pub const NOS_SHAPE_FN_UEFI: u64 = 1 << 1;
pub const NOS_SHAPE_FN_WIDE: u64 = 1 << 2;

pub const NOS_SHAPE_VAL_VOID: u64 = 0;
pub const NOS_SHAPE_VAL_BOOL: u64 = 1;
pub const NOS_SHAPE_VAL_S8: u64 = 2;
pub const NOS_SHAPE_VAL_U8: u64 = 3;
pub const NOS_SHAPE_VAL_S16: u64 = 4;
pub const NOS_SHAPE_VAL_U16: u64 = 5;
pub const NOS_SHAPE_VAL_S32: u64 = 6;
pub const NOS_SHAPE_VAL_U32: u64 = 7;
pub const NOS_SHAPE_VAL_I64: u64 = 8;
pub const NOS_SHAPE_VAL_PTR: u64 = 9;
pub const NOS_SHAPE_VAL_I128: u64 = 10;
pub const NOS_SHAPE_VAL_F16: u64 = 11;
pub const NOS_SHAPE_VAL_BF16: u64 = 12;
pub const NOS_SHAPE_VAL_F32: u64 = 13;
pub const NOS_SHAPE_VAL_F64: u64 = 14;
pub const NOS_SHAPE_VAL_F128: u64 = 15;
pub const NOS_SHAPE_VAL_VEC: u64 = 16;
pub const NOS_SHAPE_VAL_AGG_FLOAT: u64 = 17;
pub const NOS_SHAPE_VAL_AGG_DATA: u64 = 18;
pub const NOS_SHAPE_VAL_AGG_OBJECT: u64 = 19;
pub const NOS_SHAPE_VAL_S_BITINT: u64 = 20;
pub const NOS_SHAPE_VAL_U_BITINT: u64 = 21;

// ---- 関数の任意の道（3.12） ----

/// `struct nos_path`（24 byte）。
#[derive(Debug, Clone, Copy, Default)]
#[repr(C)]
pub struct Path {
    pub word: U64<LE>,
    pub choice_first: U64<LE>,
    pub choice_count: U64<LE>,
}

/// `struct nos_choice`（40 byte）。
#[derive(Debug, Clone, Copy, Default)]
#[repr(C)]
pub struct Choice {
    pub entry: U64<LE>,
    pub feature_first: U64<LE>,
    pub feature_count: U64<LE>,
    pub cpu: U64<LE>,
    pub cpu_bytes: U64<LE>,
}

// ---- スレッドごとのデータ（3.6） ----

/// `struct nos_thread`（40 byte）。
#[derive(Debug, Clone, Copy, Default)]
#[repr(C)]
pub struct Thread {
    pub template_offset: U64<LE>,
    pub file_bytes: U64<LE>,
    pub total_bytes: U64<LE>,
    pub align: U64<LE>,
    pub index_offset: U64<LE>,
}

// ---- 巻き戻し（3.8） ----

/// `struct nos_language`（16 byte）。
#[derive(Debug, Clone, Copy, Default)]
#[repr(C)]
pub struct Language {
    pub mark: U64<LE>,
    pub discard: U64<LE>,
}

pub const NOS_UNWIND_FRAME_POINTER: u64 = 0x1;
pub const NOS_UNWIND_FRAME_OFFSET: u64 = 0xFFFF_FFFF_FFFF_FFF8;

/// `struct nos_unwind_frame`（8 byte）。後ろに保たれるレジスターごとの語が続く。
#[derive(Debug, Clone, Copy, Default)]
#[repr(C)]
pub struct UnwindFrame {
    pub frame: U64<LE>,
}

/// `struct nos_unwind`（32 byte）。
#[derive(Debug, Clone, Copy, Default)]
#[repr(C)]
pub struct Unwind {
    pub start: U64<LE>,
    pub length: U64<LE>,
    pub frame_desc: U64<LE>,
    pub scope: U64<LE>,
}

pub const NOS_UNWIND_SCOPE_STOP: u64 = 1 << 0;

/// `struct nos_unwind_scope`（72 byte）。
#[derive(Debug, Clone, Copy, Default)]
#[repr(C)]
pub struct UnwindScope {
    pub bytes: U64<LE>,
    pub flags: U64<LE>,
    pub matcher: U64<LE>,
    pub sites: U64<LE>,
    pub site_count: U64<LE>,
    pub site_bytes: U64<LE>,
    pub clauses: U64<LE>,
    pub clause_count: U64<LE>,
    pub clause_bytes: U64<LE>,
}

/// `struct nos_unwind_site`（40 byte）。
#[derive(Debug, Clone, Copy, Default)]
#[repr(C)]
pub struct UnwindSite {
    pub start: U64<LE>,
    pub length: U64<LE>,
    pub landing: U64<LE>,
    pub clause_first: U64<LE>,
    pub clause_count: U64<LE>,
}

pub const NOS_UNWIND_CLAUSE_CLEANUP: u64 = 0;
pub const NOS_UNWIND_CLAUSE_CATCH_ALL: u64 = 1;
pub const NOS_UNWIND_CLAUSE_CATCH: u64 = 2;

/// `struct nos_unwind_clause`（24 byte）。
#[derive(Debug, Clone, Copy, Default)]
#[repr(C)]
pub struct UnwindClause {
    pub kind: U64<LE>,
    pub selector: U64<LE>,
    pub type_: U64<LE>,
}

// ---- 添付のデータ、デバッグ情報、出どころ（3.9、10 章） ----

/// `struct nos_attached`（32 byte）。
#[derive(Debug, Clone, Copy, Default)]
#[repr(C)]
pub struct Attached {
    pub name: U64<LE>,
    pub name_bytes: U64<LE>,
    pub offset: U64<LE>,
    pub bytes: U64<LE>,
}

/// `struct nos_debug_id`（32 byte）。
#[derive(Debug, Clone, Copy, Default)]
#[repr(C)]
pub struct DebugId {
    pub id: [U64<LE>; 4],
}

/// `struct nos_provenance`（80 byte）。
#[derive(Debug, Clone, Copy, Default)]
#[repr(C)]
pub struct Provenance {
    pub hash_name: U64<LE>,
    pub hash_name_bytes: U64<LE>,
    pub hash: U64<LE>,
    pub hash_bytes: U64<LE>,
    pub signature_name: U64<LE>,
    pub signature_name_bytes: U64<LE>,
    pub signature: U64<LE>,
    pub signature_bytes: U64<LE>,
    pub signer: U64<LE>,
    pub signer_bytes: U64<LE>,
}

// ---- ドライバーとカーネル（3.10） ----

pub const NOS_DRIVER_BOOT: u64 = 1 << 0;

/// `struct nos_driver`（8 byte）。
#[derive(Debug, Clone, Copy, Default)]
#[repr(C)]
pub struct Driver {
    pub flags: U64<LE>,
}

/// `struct nos_driver_term`（56 byte）。
#[derive(Debug, Clone, Copy, Default)]
#[repr(C)]
pub struct DriverTerm {
    pub type_: U64<LE>,
    pub name: U64<LE>,
    pub name_bytes: U64<LE>,
    pub value: U64<LE>,
    pub mask: U64<LE>,
    pub data: U64<LE>,
    pub data_bytes: U64<LE>,
}

/// `struct nos_kernel`（48 byte）。
#[derive(Debug, Clone, Copy, Default)]
#[repr(C)]
pub struct Kernel {
    pub levels: U64<LE>,
    pub image_min: U64<LE>,
    pub image_max: U64<LE>,
    pub direct_min: U64<LE>,
    pub direct_max: U64<LE>,
    pub boot_flags: U64<LE>,
}

// ---- オブジェクト（5 章） ----

pub const NOS_CHUNK_CODE: u64 = 1;
pub const NOS_CHUNK_CONSTANT: u64 = 2;
pub const NOS_CHUNK_DATA: u64 = 3;
pub const NOS_CHUNK_ZERO: u64 = 4;
pub const NOS_CHUNK_THREAD_DATA: u64 = 5;
pub const NOS_CHUNK_THREAD_ZERO: u64 = 6;
pub const NOS_CHUNK_UNWIND: u64 = 7;
pub const NOS_CHUNK_ATTACHED: u64 = 8;

pub const NOS_CHUNK_KEEP: u64 = 1 << 0;
pub const NOS_CHUNK_ASSUMED: u64 = 1 << 1;

/// `struct nos_chunk`（112 byte）。
#[derive(Debug, Clone, Copy, Default)]
#[repr(C)]
pub struct Chunk {
    pub kind: U64<LE>,
    pub flags: U64<LE>,
    pub unit: U64<LE>,
    pub align: U64<LE>,
    pub data_offset: U64<LE>,
    pub bytes: U64<LE>,
    pub reloc_first: U64<LE>,
    pub reloc_count: U64<LE>,
    pub name: U64<LE>,
    pub name_bytes: U64<LE>,
    pub table: U64<LE>,
    pub entry_bytes: U64<LE>,
    pub feature_first: U64<LE>,
    pub feature_count: U64<LE>,
}

pub const NOS_SCOPE_LOCAL: u64 = 0;
pub const NOS_SCOPE_IMAGE: u64 = 1;

pub const NOS_SYM_DEFINED: u64 = 1 << 0;
pub const NOS_SYM_REPEATABLE: u64 = 1 << 1;
pub const NOS_SYM_EXPORT: u64 = 1 << 2;
pub const NOS_SYM_IMPORT: u64 = 1 << 3;
pub const NOS_SYM_FUNCTION: u64 = 1 << 4;
pub const NOS_SYM_THREAD: u64 = 1 << 5;
pub const NOS_SYM_GATE: u64 = 1 << 6;

/// `struct nos_symbol`（80 byte）。
#[derive(Debug, Clone, Copy, Default)]
#[repr(C)]
pub struct Symbol {
    pub name: U64<LE>,
    pub name_bytes: U64<LE>,
    pub shape: U64<LE>,
    pub shape_bytes: U64<LE>,
    pub scope: U64<LE>,
    pub flags: U64<LE>,
    pub chunk: U64<LE>,
    pub offset: U64<LE>,
    pub size: U64<LE>,
    pub import_index: U64<LE>,
}

/// `struct nos_obj_import`（24 byte）。
#[derive(Debug, Clone, Copy, Default)]
#[repr(C)]
pub struct ObjImport {
    pub library: U64<LE>,
    pub library_bytes: U64<LE>,
    pub flags: U64<LE>,
}

/// `struct nos_obj_path`（48 byte）。
#[derive(Debug, Clone, Copy, Default)]
#[repr(C)]
pub struct ObjPath {
    pub base: U64<LE>,
    pub entry: U64<LE>,
    pub feature_first: U64<LE>,
    pub feature_count: U64<LE>,
    pub cpu: U64<LE>,
    pub cpu_bytes: U64<LE>,
}

/// `struct nos_obj_unwind`（32 byte）。後ろに `UnwindFrame` と同じ `saved` が続く。
#[derive(Debug, Clone, Copy, Default)]
#[repr(C)]
pub struct ObjUnwind {
    pub start: U64<LE>,
    pub length: U64<LE>,
    pub scope: U64<LE>,
    pub frame: U64<LE>,
}

pub const NOS_RELOC_ABSOLUTE64: u64 = 1;
pub const NOS_RELOC_RELATIVE32: u64 = 2;
pub const NOS_RELOC_IMAGE64: u64 = 3;
pub const NOS_RELOC_THREAD32: u64 = 4;
pub const NOS_RELOC_THREAD64: u64 = 5;
pub const NOS_RELOC_WORD_RELATIVE32: u64 = 6;
pub const NOS_RELOC_THREAD_INDEX_RELATIVE32: u64 = 7;
pub const NOS_RELOC_RELATIVE64: u64 = 8;
pub const NOS_RELOC_THREAD_DIRECT32: u64 = 9;

/// `struct nos_relocation`（32 byte）。
#[derive(Debug, Clone, Copy, Default)]
#[repr(C)]
pub struct Relocation {
    pub offset: U64<LE>,
    pub symbol: U64<LE>,
    pub kind: U64<LE>,
    pub addend: I64<LE>,
}

// ---- デバッグ情報（.NDBG、10 章） ----

/// `struct nos_debug_line`（40 byte）。
#[derive(Debug, Clone, Copy, Default)]
#[repr(C)]
pub struct DebugLine {
    pub start: U64<LE>,
    pub file: U64<LE>,
    pub line: U64<LE>,
    pub column: U64<LE>,
    pub inlined: U64<LE>,
}

/// `struct nos_debug_function`（32 byte）。
#[derive(Debug, Clone, Copy, Default)]
#[repr(C)]
pub struct DebugFunction {
    pub start: U64<LE>,
    pub length: U64<LE>,
    pub name: U64<LE>,
    pub name_bytes: U64<LE>,
}

/// `struct nos_debug_inline`（48 byte）。
#[derive(Debug, Clone, Copy, Default)]
#[repr(C)]
pub struct DebugInline {
    pub name: U64<LE>,
    pub name_bytes: U64<LE>,
    pub file: U64<LE>,
    pub line: U64<LE>,
    pub column: U64<LE>,
    pub parent: U64<LE>,
}

/// `struct nos_obj_debug_function`（32 byte）。
#[derive(Debug, Clone, Copy, Default)]
#[repr(C)]
pub struct ObjDebugFunction {
    pub symbol: U64<LE>,
    pub length: U64<LE>,
    pub name: U64<LE>,
    pub name_bytes: U64<LE>,
}

/// `struct nos_obj_debug_line`（48 byte）。
#[derive(Debug, Clone, Copy, Default)]
#[repr(C)]
pub struct ObjDebugLine {
    pub function: U64<LE>,
    pub offset: U64<LE>,
    pub file: U64<LE>,
    pub line: U64<LE>,
    pub column: U64<LE>,
    pub inlined: U64<LE>,
}

const _: () = assert!(core::mem::size_of::<Head>() == 64);
const _: () = assert!(core::mem::size_of::<Table>() == 48);
const _: () = assert!(core::mem::size_of::<Name>() == 16);
const _: () = assert!(core::mem::size_of::<Architecture>() == 48);
const _: () = assert!(core::mem::size_of::<Region>() == 48);
const _: () = assert!(core::mem::size_of::<Library>() == 32);
const _: () = assert!(core::mem::size_of::<Import>() == 56);
const _: () = assert!(core::mem::size_of::<Export>() == 40);
const _: () = assert!(core::mem::size_of::<ExportAddress>() == 16);
const _: () = assert!(core::mem::size_of::<Forward>() == 40);
const _: () = assert!(core::mem::size_of::<Path>() == 24);
const _: () = assert!(core::mem::size_of::<Choice>() == 40);
const _: () = assert!(core::mem::size_of::<Thread>() == 40);
const _: () = assert!(core::mem::size_of::<Language>() == 16);
const _: () = assert!(core::mem::size_of::<UnwindFrame>() == 8);
const _: () = assert!(core::mem::size_of::<Unwind>() == 32);
const _: () = assert!(core::mem::size_of::<UnwindScope>() == 72);
const _: () = assert!(core::mem::size_of::<UnwindSite>() == 40);
const _: () = assert!(core::mem::size_of::<UnwindClause>() == 24);
const _: () = assert!(core::mem::size_of::<Attached>() == 32);
const _: () = assert!(core::mem::size_of::<DebugId>() == 32);
const _: () = assert!(core::mem::size_of::<Provenance>() == 80);
const _: () = assert!(core::mem::size_of::<Driver>() == 8);
const _: () = assert!(core::mem::size_of::<DriverTerm>() == 56);
const _: () = assert!(core::mem::size_of::<Kernel>() == 48);
const _: () = assert!(core::mem::size_of::<Chunk>() == 112);
const _: () = assert!(core::mem::size_of::<Symbol>() == 80);
const _: () = assert!(core::mem::size_of::<ObjImport>() == 24);
const _: () = assert!(core::mem::size_of::<ObjPath>() == 48);
const _: () = assert!(core::mem::size_of::<ObjUnwind>() == 32);
const _: () = assert!(core::mem::size_of::<Relocation>() == 32);
const _: () = assert!(core::mem::size_of::<DebugLine>() == 40);
const _: () = assert!(core::mem::size_of::<DebugFunction>() == 32);
const _: () = assert!(core::mem::size_of::<DebugInline>() == 48);
const _: () = assert!(core::mem::size_of::<ObjDebugFunction>() == 32);
const _: () = assert!(core::mem::size_of::<ObjDebugLine>() == 48);

unsafe_impl_pod!(
    Head,
    Table,
    Name,
    Architecture,
    Region,
    Library,
    Import,
    Export,
    ExportAddress,
    Forward,
    Path,
    Choice,
    Thread,
    Language,
    UnwindFrame,
    Unwind,
    UnwindScope,
    UnwindSite,
    UnwindClause,
    Attached,
    DebugId,
    Provenance,
    Driver,
    DriverTerm,
    Kernel,
    Chunk,
    Symbol,
    ObjImport,
    ObjPath,
    ObjUnwind,
    Relocation,
    DebugLine,
    DebugFunction,
    DebugInline,
    ObjDebugFunction,
    ObjDebugLine,
);

/// `data` の先頭が NOS のファイルなら、その種類（`NOS_KIND_*`）。
pub fn file_kind(data: &[u8]) -> Option<u64> {
    if data.len() < 16 || data[..8] != NOS_MAGIC {
        return None;
    }
    Some(u64::from_le_bytes([
        data[8], data[9], data[10], data[11], data[12], data[13], data[14], data[15],
    ]))
}

/// アーキテクチャーの NOS の名前（`docs/nos.md` の 3.11）。
pub fn architecture_name(architecture: crate::Architecture) -> Option<&'static str> {
    match architecture {
        crate::Architecture::X86_64 => Some("x86-64"),
        crate::Architecture::Aarch64 => Some("aarch64"),
        _ => None,
    }
}

/// NOS のアーキテクチャーの名前から [`crate::Architecture`] を返す。
pub fn architecture_from_name(name: &[u8]) -> crate::Architecture {
    match name {
        b"x86-64" => crate::Architecture::X86_64,
        b"aarch64" => crate::Architecture::Aarch64,
        _ => crate::Architecture::Unknown,
    }
}
