//! Nocturne：利用者はサービス accounts の自分の記録（`n_accounts_call` の self）、言語は言語の設定（`n_locale_languages`）、
//! 機械の名は設定の機械の名（`n_machine_name`）、OS の名は `n_machine_info` の `os`。

use std::{
    ffi::OsString,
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
    let mut request = libc::n_accounts_request::default();
    request.op = libc::n_accounts_op::SELF;
    let mut reply = libc::n_accounts_reply::default();
    let r = unsafe { libc::n_accounts_call(&request, &mut reply) };
    if r < 0 {
        return Err(failure(r));
    }
    text(&reply.account.name)
}

fn machine_name() -> Result<String> {
    let mut name = [0u8; 64];
    let r = unsafe { libc::n_machine_name(name.as_mut_ptr(), name.len()) };
    if r < 0 {
        return Err(failure(r));
    }
    text(&name[..(r as usize).min(name.len())])
}

impl Target for Os {
    fn lang_prefs(self) -> Result<LanguagePreferences> {
        let mut tags = [0u8; 64];
        let n = unsafe { libc::n_locale_languages(tags.as_mut_ptr(), tags.len()) };
        let n = usize::try_from(n).unwrap_or(0).min(tags.len());
        let tags = text(&tags[..n])?;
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
        let mut info = libc::n_machine::default();
        let r = unsafe { libc::n_machine_info(&mut info) };
        if r < 0 {
            return Err(failure(r));
        }
        text(&info.os)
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
