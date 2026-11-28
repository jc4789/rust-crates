//! Nocturne：利用者はサービス accounts の自分の記録（`KABI_ACCOUNTS_SELF`）、言語は言語の設定（`n_locale_languages`）、
//! 機械の名は設定の機械の名（`n_machine_name`）、OS の名は `kabi_sysinfo`。

use std::{
    ffi::{CStr, OsString},
    mem,
    prelude::rust_2021::*,
    str::FromStr,
};

use crate::{
    os::{Os, Target},
    CpuArchitecture, DesktopEnvironment, Error, Language, LanguagePreferences,
    Platform, Result,
};

/// 終端の 0 までの UTF-8。
fn text(bytes: &[u8]) -> Result<String> {
    let end = bytes.iter().position(|&b| b == 0).unwrap_or(bytes.len());
    String::from_utf8(bytes[..end].to_vec())
        .map_err(|_| Error::with_invalid_data("Not valid UTF-8"))
}

fn failure(r: libc::n_result) -> Error {
    Error::from_io(std::io::Error::from_raw_os_error((-r) as i32))
}

/// 呼ぶ側の利用者の名。システムの身元（利用者 0）には利用者の記録が無い。
fn account_name() -> Result<String> {
    let mut request: libc::kabi_accounts_request = unsafe { mem::zeroed() };
    request.op = libc::KABI_ACCOUNTS_SELF as u32;
    let mut reply: libc::kabi_accounts_reply = unsafe { mem::zeroed() };
    let r = unsafe { libc::n_accounts_call(&request, &mut reply) };
    if r < 0 {
        return Err(failure(r));
    }
    if reply.result < 0 {
        return Err(failure(reply.result as libc::n_result));
    }
    let name = reply.account.name.map(|c| c as u8);
    text(&name)
}

fn machine_name() -> Result<String> {
    let mut name = [0u8; 64];
    let r = unsafe { libc::n_machine_name(name.as_mut_ptr().cast(), name.len()) };
    if r < 0 {
        return Err(failure(r));
    }
    text(&name)
}

impl Target for Os {
    fn lang_prefs(self) -> Result<LanguagePreferences> {
        let mut tags = [0u8; 64];
        let n = unsafe { libc::n_locale_languages(tags.as_mut_ptr().cast(), tags.len()) };
        let tags = text(&tags[..n.min(tags.len())])?;
        Ok(LanguagePreferences {
            fallbacks: tags
                .split(',')
                .filter(|t| !t.is_empty())
                .map(Language::from_str)
                .collect::<Result<_>>()?,
            ..Default::default()
        })
    }

    /// accounts の記録は名を一つだけ持つ。
    fn realname(self) -> Result<OsString> {
        account_name().map(OsString::from)
    }

    fn username(self) -> Result<OsString> {
        account_name().map(OsString::from)
    }

    fn devicename(self) -> Result<OsString> {
        machine_name().map(OsString::from)
    }

    fn hostname(self) -> Result<String> {
        machine_name()
    }

    fn distro(self) -> Result<String> {
        let mut info: libc::kabi_sysinfo = unsafe { mem::zeroed() };
        let r = unsafe { libc::n_machine_info(&mut info) };
        if r < 0 {
            return Err(failure(r));
        }
        let os = unsafe { CStr::from_ptr(info.os.as_ptr()) };
        text(os.to_bytes())
    }

    /// 窓の系はシステムのもの（シェルと窓の管理）で、名を持たない。
    fn desktop_env(self) -> Option<DesktopEnvironment> {
        Some(DesktopEnvironment::Unknown("Nocturne".to_string()))
    }

    fn platform(self) -> Platform {
        Platform::Unknown("Nocturne".to_string())
    }

    fn arch(self) -> Result<CpuArchitecture> {
        Ok(CpuArchitecture::X64)
    }
}
