//! Nocturne のライブラリーの読み込み（Nocturne の docs/records/nos-20261127/sekkei.md の 2.8 と 2.10）。
//!
//! ライブラリーは .NLIB のイメージで、中核のライブラリーが読み込み、シンボルはイメージのハンドルとプロバイダーの
//! 名前の二段で引く。読み込んだイメージはプロセスの終わりまで外れないので、[`Library`] を落としても、
//! [`Library::close`] を呼んでも何も外れない。プロセスの全部のイメージを名前で探す形（UNIX の `dlopen(NULL)`、
//! Windows の `GetModuleHandleExW(0, NULL)`）は無い。
//!
//! - [`Library::with_contract`]：呼ぶ側が使う契約（プロバイダー、major、要る minor）を名指す実装の読み込み
//!   （`n_image_load`）。契約を提供しないイメージは読み込まず、シンボルはそのプロバイダーのエクスポートから引く。
//! - [`Library::new`]（と、それを使う [`crate::Library::new`]）：契約を名指さない依存の読み込み
//!   （`n_image_load_dependency`）。シンボルはイメージの中を名前だけで引く。
//! - [`Library::for_provider`]：プロセスに一つのプロバイダー（SINGLE）の、もう結ばれている提供者のイメージ。
//!
//! 文書から読み込むので、実行できる記憶を新しく作る権利を持たないプロセスは読み込めない。

use crate::as_filename::AsFilename;
use crate::as_symbol_name::AsSymbolName;
use crate::util::ensure_compatible_types;
use alloc::ffi::CString;
use alloc::format;
use alloc::string::String;
use alloc::vec::Vec;
use core::ffi::{c_char, c_void, CStr};
use core::{fmt, marker, ptr};

/// 読み込んだライブラリー（プラットフォームの側。[`crate::Library`] の中身）。
pub struct Library {
    image: libc::n_image,
    /// 引くプロバイダー。`None` ならイメージの中を名前だけで引く。
    provider: Option<CString>,
}

// イメージの一覧の項はプロセスの終わりまで動かず変わらず、n_image_symbol はどのスレッドからも呼べる。
unsafe impl Send for Library {}
unsafe impl Sync for Library {}

impl Library {
    /// `filename` のライブラリーを依存の読み込みで読み込む。シンボルはイメージの中を名前だけで引く（名前が
    /// イメージの二つのプロバイダーにあれば引けない）。
    ///
    /// # Safety
    ///
    /// 読み込みはライブラリーの init を走らせる。中身の分からない外の関数を呼ぶのと同じ条件が要る。
    pub unsafe fn new(filename: impl AsFilename) -> Result<Library, crate::Error> {
        filename.nocturne_filename(|path| unsafe { load(path, None, 0, 0) })
    }

    /// `filename` のライブラリーを、契約 `provider` の `major` を `minor` 以上の版で提供するイメージとして
    /// 読み込む（major 0 では `minor` と等しい版）。シンボルは `provider` のエクスポートから引く。
    ///
    /// # Safety
    ///
    /// [`Library::new`] と同じ。
    pub unsafe fn with_contract(
        filename: impl AsFilename,
        provider: impl AsSymbolName,
        major: u32,
        minor: u32,
    ) -> Result<Library, crate::Error> {
        provider.symbol_name(|provider| {
            let provider = unsafe { CStr::from_ptr(provider) };
            filename.nocturne_filename(|path| unsafe { load(path, Some(provider), major, minor) })
        })
    }

    /// プロセスに一つのプロバイダー `provider` の `major` の提供者のイメージ。シンボルは `provider` の
    /// エクスポートから引く。プロバイダーが SINGLE でないか、プロセスに提供者が無ければ誤り。
    pub fn for_provider(provider: impl AsSymbolName, major: u32) -> Result<Library, crate::Error> {
        provider.symbol_name(|provider| {
            let provider = unsafe { CStr::from_ptr(provider) };
            let name = provider.to_bytes();
            let mut image = libc::n_image::default();
            if unsafe { libc::n_image_for_provider(name.as_ptr(), name.len(), major, &mut image) } < 0 {
                return Err(crate::Error::ImageLoad {
                    source: crate::error::NocturneError(text(format!(
                        "プロセスに、プロセスに一つのプロバイダー {} {} の提供者が無い",
                        provider.to_string_lossy(),
                        major
                    ))),
                });
            }
            Ok(Library { image, provider: Some(provider.into()) })
        })
    }

    /// シンボル `symbol` の番地を引く。
    ///
    /// # Safety
    ///
    /// `T` はシンボルの本当の型でなければならない。
    pub unsafe fn get<T>(&self, symbol: impl AsSymbolName) -> Result<Symbol<T>, crate::Error> {
        ensure_compatible_types::<T, *mut c_void>()?;
        symbol.symbol_name(|name| {
            let provider = self.provider.as_deref().map_or(&[][..], CStr::to_bytes);
            let wanted = unsafe { CStr::from_ptr(name) }.to_bytes();
            let address = unsafe {
                libc::n_image_symbol(self.image.base, provider.as_ptr(), provider.len(), wanted.as_ptr(), wanted.len())
            };
            if address <= 0 {
                let name = String::from_utf8_lossy(wanted);
                let message = match &self.provider {
                    Some(p) => format!("プロバイダー {} のエクスポート {} が無い", p.to_string_lossy(), name),
                    None => format!("エクスポート {} が無いか、二つのプロバイダーにある", name),
                };
                return Err(crate::Error::ImageSymbol { source: crate::error::NocturneError(text(message)) });
            }
            Ok(Symbol { pointer: ptr::with_exposed_provenance_mut(address as usize), pd: marker::PhantomData })
        })
    }

    /// 何もしない：イメージはプロセスの終わりまで外れない。
    pub fn close(self) -> Result<(), crate::Error> {
        Ok(())
    }
}

impl fmt::Debug for Library {
    fn fmt(&self, f: &mut fmt::Formatter) -> fmt::Result {
        let base = self.image.base;
        match &self.provider {
            Some(p) => f.write_fmt(format_args!("Library@{:#x} ({:?})", base, p)),
            None => f.write_fmt(format_args!("Library@{:#x}", base)),
        }
    }
}

/// 出力の文（`out text`）を全部受ける：足りなければ要る大きさで呼び直す。
fn out_text(fill: &mut dyn FnMut(*mut u8, usize) -> libc::n_result) -> Result<Vec<u8>, libc::n_result> {
    let mut room = Vec::new();
    room.resize(256, 0u8);
    loop {
        let n = fill(room.as_mut_ptr(), room.len());
        if n < 0 {
            return Err(n);
        }
        if n as usize <= room.len() {
            room.truncate(n as usize);
            return Ok(room);
        }
        room.resize(n as usize, 0);
    }
}

/// 文書 `path` を読むために開き、`provider` の契約（`None` なら依存の読み込み）で読み込む。相対のパスは今のフォルダーの
/// 中で完全にする。
unsafe fn load(
    path: *const c_char,
    provider: Option<&CStr>,
    major: u32,
    minor: u32,
) -> Result<Library, crate::Error> {
    let name = unsafe { CStr::from_ptr(path) }.to_bytes();
    let shown = String::from_utf8_lossy(name);
    let failed = |r: libc::n_result| crate::Error::ImageLoad {
        source: crate::error::NocturneError(text(format!("{}：{}", shown, result_text(r)))),
    };
    let full = out_text(&mut |p, cap| unsafe { libc::n_path_complete(name.as_ptr(), name.len(), p, cap) })
        .map_err(failed)?;
    let mut document = libc::n_document { handle: -1 };
    let r = unsafe { libc::n_document_open(full.as_ptr(), full.len(), libc::n_document_access::READ, &mut document) };
    if r < 0 {
        return Err(failed(r));
    }
    let process_table = libc::n_handle { handle: -1 };
    let mut image = libc::n_image::default();
    let r = unsafe {
        match provider {
            Some(p) => {
                let p = p.to_bytes();
                libc::n_image_load(document, process_table, p.as_ptr(), p.len(), major, minor, &mut image)
            }
            None => libc::n_image_load_dependency(document, process_table, &mut image),
        }
    };
    unsafe { libc::n_handle_close(libc::n_handle { handle: document.handle }) };
    if r < 0 {
        let message = if r == -(libc::N_ERR_WRONG_GENERATION as libc::n_result) {
            let p = provider.map(CStr::to_string_lossy).unwrap_or_default();
            format!("{}：契約 {} {}.{} を提供しない", shown, p, major, minor)
        } else {
            format!("{}：{}", shown, link_failure(r))
        };
        return Err(crate::Error::ImageLoad { source: crate::error::NocturneError(text(message)) });
    }
    Ok(Library { image, provider: provider.map(|p| CString::from(p)) })
}

fn result_text(r: libc::n_result) -> String {
    let bytes = out_text(&mut |p, cap| unsafe { libc::n_result_text(r, p, cap) }).unwrap_or_default();
    String::from_utf8_lossy(&bytes).into_owned()
}

/// 呼んだスレッドの最後の読み込みが失敗した理由の文：結び付けの失敗なら中核のライブラリーの文
/// （`n_locale_link_failure`）、ほかは結果の文。
fn link_failure(r: libc::n_result) -> String {
    let mut f = libc::n_link_failure::default();
    if unsafe { libc::n_image_failure(&mut f) } < 0 {
        return result_text(r);
    }
    match out_text(&mut |p, cap| unsafe { libc::n_locale_link_failure(&f, p, cap) }) {
        Ok(why) => String::from_utf8_lossy(&why).into_owned(),
        Err(_) => result_text(r),
    }
}

fn text(message: String) -> CString {
    // 文は Nocturne の名前と中核のライブラリーの文から作り、NUL を持たない。
    CString::new(message).unwrap_or_default()
}

/// ライブラリーのシンボル（プラットフォームの側。[`crate::Symbol`] の中身）。イメージは外れないので、
/// 番地はプロセスの終わりまで使える。
pub struct Symbol<T> {
    pointer: *mut c_void,
    pd: marker::PhantomData<T>,
}

impl<T> Symbol<T> {
    /// シンボルの番地。
    pub fn into_raw(self) -> *mut c_void {
        self.pointer
    }

    /// シンボルの番地。
    pub fn as_raw_ptr(self) -> *mut c_void {
        self.pointer
    }
}

impl<T> Symbol<Option<T>> {
    /// 番地が null でなければ `Some`。
    pub fn lift_option(self) -> Option<Symbol<T>> {
        if self.pointer.is_null() {
            None
        } else {
            Some(Symbol { pointer: self.pointer, pd: marker::PhantomData })
        }
    }
}

unsafe impl<T: Send> Send for Symbol<T> {}
unsafe impl<T: Sync> Sync for Symbol<T> {}

impl<T> Clone for Symbol<T> {
    fn clone(&self) -> Symbol<T> {
        Symbol { ..*self }
    }
}

impl<T> core::ops::Deref for Symbol<T> {
    type Target = T;
    fn deref(&self) -> &T {
        unsafe { &*(&self.pointer as *const *mut _ as *const T) }
    }
}

impl<T> fmt::Debug for Symbol<T> {
    fn fmt(&self, f: &mut fmt::Formatter) -> fmt::Result {
        f.write_fmt(format_args!("Symbol@{:p}", self.pointer))
    }
}
