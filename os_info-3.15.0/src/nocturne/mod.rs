//! Nocturne：64 bit ネイティブ OS。

use log::trace;

use crate::{Bitness, Info, Type, Version};

pub fn current_platform() -> Info {
    trace!("nocturne::current_platform is called");
    let info = Info {
        os_type: Type::Nocturne,
        version: Version::Unknown,
        codename: None,
        bitness: Bitness::X64,
        architecture: Some("x86_64".to_string()),
        ..Default::default()
    };
    trace!("Returning {:?}", info);
    info
}

#[cfg(test)]
mod tests {
    use super::*;
    use pretty_assertions::assert_eq;

    #[test]
    fn os_type() {
        assert_eq!(Type::Nocturne, current_platform().os_type());
    }
}
