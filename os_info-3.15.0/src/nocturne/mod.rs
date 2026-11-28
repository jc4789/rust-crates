//! Nocturne：系の名と版は `n_machine_info` の `os`（「Nocturne 0.9 "Moonrise"」の形）。カーネルは x86_64 だけ。

use log::trace;

use crate::{Bitness, Info, Type, Version};

pub fn current_platform() -> Info {
    trace!("nocturne::current_platform is called");
    let mut si = libc::kabi_sysinfo::default();
    // crate は unsafe_code を拒み、C を呼ぶ所だけで許す（macos と ios の項と同じ）。
    #[allow(unsafe_code)]
    let said = if unsafe { libc::n_machine_info(&mut si) } >= 0 { os_text(&si.os) } else { String::new() };
    let (version, codename) = version_and_codename(&said);
    let info = Info {
        os_type: Type::Nocturne,
        version: version.map(Version::from_string).unwrap_or(Version::Unknown),
        codename,
        bitness: Bitness::X64,
        architecture: Some("x86_64".to_string()),
        ..Default::default()
    };
    trace!("Returning {:?}", info);
    info
}

fn os_text(os: &[libc::c_char]) -> String {
    let bytes: Vec<u8> = os.iter().take_while(|&&c| c != 0).map(|&c| c as u8).collect();
    String::from_utf8_lossy(&bytes).into_owned()
}

/// 「Nocturne <版> "<名>"」から版と名。
fn version_and_codename(said: &str) -> (Option<String>, Option<String>) {
    let Some(rest) = said.strip_prefix("Nocturne ") else { return (None, None) };
    let (version, name) = rest.split_once(' ').unwrap_or((rest, ""));
    let name = name.trim().trim_matches('"');
    (Some(version.to_string()), (!name.is_empty()).then(|| name.to_string()))
}

#[cfg(test)]
mod tests {
    use super::*;
    use pretty_assertions::assert_eq;

    #[test]
    fn os_type() {
        assert_eq!(Type::Nocturne, current_platform().os_type());
    }

    #[test]
    fn parts() {
        assert_eq!(
            (Some("0.9".to_string()), Some("Moonrise".to_string())),
            version_and_codename("Nocturne 0.9 \"Moonrise\"")
        );
    }
}
