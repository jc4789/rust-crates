//! Nocturne OS：自前のネイティブ ABI を持つ OS。UNIX でも POSIX でもない。
//!
//! この項は Nocturne の C ライブラリーが本当に持つ口だけを持つ：ネイティブの口（`user/include/nocturne.h`、
//! `nocturne_services.h` と、それが引く `common/abi.h` ほかの ABI の型と `N_*` の値）と ISO C。中身の
//! `bindings.rs` は、その見出しから `ports/rust/build.py libc` が `scripts/rustbind.py` で作る。宣言は見出しにだけあり、
//! ここで手で書き足さない。見出しが変われば作り直す。

// 不完全な C の型（FILE、n_audio_stream ほか）は大きさ 0 の struct。指し示すだけで値として写さないので
// Copy を持たない。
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
