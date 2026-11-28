//! Nocturne：システムが信頼する根は C:\Nocturne\Certificates（`KABI_FOLDER_CERTIFICATES`）の文書。各文書は CERTIFICATE の
//! 塊を幾つでも持つ PEM か、証明書一枚の DER（user/libc/tls.c と同じ規則）。

use std::path::PathBuf;

use crate::{CertPaths, CertificateResult};

pub fn load_native_certs() -> CertificateResult {
    let folder = &libc::KABI_FOLDER_CERTIFICATES[..libc::KABI_FOLDER_CERTIFICATES.len() - 1];
    CertPaths {
        file: None,
        dirs: vec![PathBuf::from(std::str::from_utf8(folder).expect("KABI_FOLDER_CERTIFICATES is UTF-8"))],
    }
    .load()
}
