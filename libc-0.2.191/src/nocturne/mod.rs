//! Nocturne OS：自前のネイティブ ABI を持つ OS。UNIX でも POSIX でもない。
//!
//! この項は Nocturne の中核のライブラリー（`core.NLIB`）と ISO C のライブラリー（`c.NLIB`）が本当に持つ口だけを持つ：
//! `bindings.rs` は見出し（`user/runtime/include/nocturne/core.h` と `user/lib/c/include`）から `scripts/rustbind.py` で
//! 作り、各関数は提供するライブラリーごとに `#[link(name = "core")]` または `#[link(name = "c")]` で分ける。宣言は見出しに
//! だけあり、ここで手で書き足さない。

// 不完全な C の型（FILE ほか）は大きさ 0 の struct。指し示すだけで値として写さないので Copy を持たない。
#[allow(
    missing_copy_implementations,
    missing_debug_implementations,
    non_camel_case_types,
    non_upper_case_globals,
    non_snake_case,
    dead_code,
    unused_imports
)]
mod bindings;
pub use self::bindings::*;

// scripts/rustbind.py は <stddef.h>・<stdint.h> のこの名を Rust の基本の型へ直に写し、typedef を出さない
// （`PRIMITIVE_TYPEDEFS`）。ISO C の名として同じ写しをここに置く。幅を持つ整数
// （int8_t ほか）は crate の `primitives` が持つ。
pub type size_t = usize;
pub type ptrdiff_t = isize;
pub type intptr_t = isize;
pub type uintptr_t = usize;
