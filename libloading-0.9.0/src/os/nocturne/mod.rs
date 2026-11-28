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
use core::ffi::{c_char, c_void, CStr};
use core::{fmt, marker, ptr};

/// 読み込んだライブラリー（プラットフォームの側。[`crate::Library`] の中身）。
pub struct Library {
    image: *const libc::n_image,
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
            let image = unsafe { libc::n_image_for_provider(provider.as_ptr(), major) };
            if image.is_null() {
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
            let provider = self.provider.as_deref().map_or(ptr::null(), CStr::as_ptr);
            let pointer = unsafe { libc::n_image_symbol(self.image, provider, name) };
            if pointer.is_null() {
                let name = unsafe { CStr::from_ptr(name) }.to_string_lossy();
                let message = match &self.provider {
                    Some(p) => format!("プロバイダー {} のエクスポート {} が無い", p.to_string_lossy(), name),
                    None => format!("エクスポート {} が無いか、二つのプロバイダーにある", name),
                };
                return Err(crate::Error::ImageSymbol { source: crate::error::NocturneError(text(message)) });
            }
            Ok(Symbol { pointer, pd: marker::PhantomData })
        })
    }

    /// 何もしない：イメージはプロセスの終わりまで外れない。
    pub fn close(self) -> Result<(), crate::Error> {
        Ok(())
    }
}

impl fmt::Debug for Library {
    fn fmt(&self, f: &mut fmt::Formatter) -> fmt::Result {
        let base = unsafe { (*self.image).base };
        match &self.provider {
            Some(p) => f.write_fmt(format_args!("Library@{:#x} ({:?})", base, p)),
            None => f.write_fmt(format_args!("Library@{:#x}", base)),
        }
    }
}

/// 読むために開いた文書 `path` を、`provider` の契約（`None` なら依存の読み込み）で読み込む。
unsafe fn load(
    path: *const c_char,
    provider: Option<&CStr>,
    major: u32,
    minor: u32,
) -> Result<Library, crate::Error> {
    let shown = unsafe { CStr::from_ptr(path) }.to_string_lossy();
    let document = unsafe { libc::n_document_open(path, libc::N_DOCUMENT_READ as core::ffi::c_int) };
    if document < 0 {
        let why = result_text(document as libc::n_result);
        return Err(crate::Error::ImageLoad {
            source: crate::error::NocturneError(text(format!("{}：{}", shown, why))),
        });
    }
    let mut image: *const libc::n_image = ptr::null();
    let r = unsafe {
        match provider {
            Some(p) => libc::n_image_load(document, -1, p.as_ptr(), major, minor, &mut image),
            None => libc::n_image_load_dependency(document, -1, &mut image),
        }
    };
    unsafe { libc::n_handle_close(document) };
    if r < 0 {
        let message = if r == -(libc::N_ERR_WRONG_GENERATION as libc::n_result) {
            let p = provider.map(CStr::to_string_lossy).unwrap_or_default();
            format!("{}：契約 {} {}.{} を提供しない", shown, p, major, minor)
        } else {
            format!("{}：{}", shown, link_failure(r))
        };
        return Err(crate::Error::ImageLoad { source: crate::error::NocturneError(text(message)) });
    }
    Ok(Library { image, provider: provider.map(CStr::to_owned) })
}

fn result_text(r: libc::n_result) -> String {
    unsafe { CStr::from_ptr(libc::n_result_text(r)) }.to_string_lossy().into_owned()
}

/// 呼んだスレッドの最後の読み込みが失敗した理由の文。
fn link_failure(r: libc::n_result) -> String {
    let mut f = libc::n_link_failure::default();
    if unsafe { libc::n_image_failure(&mut f) } < 0 {
        return result_text(r);
    }
    let why = match f.reason {
        libc::N_LINK_PROVIDER => String::from("要るプロバイダーが無い"),
        libc::N_LINK_VERSION => String::from("提供者の版が要求に合わない"),
        libc::N_LINK_SYMBOL => String::from("要るシンボルが無い"),
        libc::N_LINK_CYCLE => String::from("プロバイダーの依存に輪がある"),
        libc::N_LINK_SINGLE => String::from("プロセスに一つのプロバイダーの結び付けが合わない"),
        libc::N_LINK_REPLACEMENT => String::from("置き換えの項が置き換えられるエクスポートを指さない"),
        libc::N_LINK_ABI => String::from("nocturne.abi を要求できないイメージが要求した"),
        libc::N_LINK_KIND => String::from("イメージの種類が読み込みに合わないか、壊れている"),
        libc::N_LINK_CONFLICT => String::from("プログラムが提供するプロバイダーを、ほかのイメージも提供する"),
        libc::N_LINK_RUNTIME => String::from("プロセスのランタイムを二つ目として読み込もうとした"),
        _ => result_text(r),
    };
    let field = |s: &[c_char]| {
        let bytes: alloc::vec::Vec<u8> = s.iter().take_while(|&&c| c != 0).map(|&c| c as u8).collect();
        String::from_utf8_lossy(&bytes).into_owned()
    };
    let symbol = field(&f.symbol);
    format!(
        "{}（{} の要求 {} {}.{}{}{}）",
        why,
        field(&f.image),
        field(&f.provider),
        f.major,
        f.minor,
        if symbol.is_empty() { "" } else { " の " },
        symbol
    )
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
