//! Nocturne OS：自前のネイティブ ABI を持つ OS。UNIX でも POSIX でもない。
//!
//! この項は Nocturne の中核のライブラリーが本当に持つ口だけを持つ：契約 `nocturne.core`（Nocturne の
//! `user/runtime/contracts/nocturne.core.1`）の生の層 `contract.rs` と、ISO C と HTTP の client の宣言
//! `bindings.rs`。どちらも `ports/rust/build.py libc` が作る（`contract.rs` は契約の生成器の Rust の生の層、`bindings.rs` は
//! 見出しから `scripts/rustbind.py`）。宣言は定義と見出しにだけあり、ここで手で書き足さない。契約か見出しが変われば
//! 作り直す（Nocturne の組みが CRATES_FORK_COMMIT の中身と比べ、違えば止まる）。

// 契約の生の層は値の型の全部に Debug と Copy を付けない（生成器の形。libc の lint は警告だけ）。
#[allow(missing_debug_implementations, missing_copy_implementations)]
mod contract;
pub use self::contract::*;

// 不完全な C の型（FILE ほか）は大きさ 0 の struct。指し示すだけで値として写さないので Copy を持たない。
#[allow(missing_copy_implementations)]
mod bindings;
pub use self::bindings::*;

// scripts/rustbind.py は <stddef.h>・<stdint.h> のこの名を Rust の基本の型へ直に写し、typedef を出さない
// （`PRIMITIVE_TYPEDEFS`）。ISO C の名として同じ写しをここに置く。幅を持つ整数
// （int8_t ほか）は crate の `primitives` が持つ。
pub type size_t = usize;
pub type ptrdiff_t = isize;
pub type intptr_t = isize;
pub type uintptr_t = usize;
