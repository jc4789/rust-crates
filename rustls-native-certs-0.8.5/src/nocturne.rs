//! Nocturne：システムが信頼する根は証明書のフォルダー（`n_certificates_folder`）の文書。各文書は CERTIFICATE の
//! 塊を幾つでも持つ PEM か、証明書一枚の DER（user/lib/http の TLS と同じ規則）。

use std::path::PathBuf;

use crate::{CertPaths, CertificateResult};

pub fn load_native_certs() -> CertificateResult {
    let mut room = vec![0u8; 256];
    loop {
        // n_certificates_folder は全部の byte の数を返す。足りなければ広げて呼び直す。
        let n = unsafe { libc::n_certificates_folder(room.as_mut_ptr(), room.len()) };
        let n = usize::try_from(n).expect("n_certificates_folder does not fail");
        if n <= room.len() {
            room.truncate(n);
            break;
        }
        room.resize(n, 0);
    }
    CertPaths {
        file: None,
        dirs: vec![PathBuf::from(String::from_utf8(room).expect("the certificates folder is UTF-8"))],
    }
    .load()
}
