//! Linux-specific implementation of platform metadata retrieval.

use crate::errors::{DiffScanError, Result};
use std::fs;
use std::os::unix::fs::MetadataExt;
use std::path::Path;

/// Retrieves Linux-specific file metadata and permissions (e.g. owner UID, Unix permissions).
pub fn get_metadata(path: &Path) -> Result<super::PlatformMetadata> {
    let metadata = fs::symlink_metadata(path).map_err(|e| DiffScanError::Io {
        path: path.to_path_buf(),
        source: e,
    })?;

    let is_hidden = path
        .file_name()
        .map(|n| n.to_string_lossy().starts_with('.'))
        .unwrap_or(false);

    let mode = metadata.mode();
    let owner_uid = metadata.uid();
    let permissions = format_permissions(mode);

    Ok(super::PlatformMetadata {
        is_hidden,
        is_system: false,
        is_readonly: metadata.permissions().readonly(),
        owner: Some(owner_uid.to_string()),
        permissions: Some(permissions),
    })
}

/// Formats a Unix permission mask integer into standard rwxrwxrwx character sequence representation.
fn format_permissions(mode: u32) -> String {
    let mut s = String::with_capacity(9);
    let chars = ['r', 'w', 'x'];
    for i in (0..3).rev() {
        let shift = i * 3;
        let bits = (mode >> shift) & 0x7;
        s.push(if bits & 4 != 0 { chars[0] } else { '-' });
        s.push(if bits & 2 != 0 { chars[1] } else { '-' });
        s.push(if bits & 1 != 0 { chars[2] } else { '-' });
    }
    s
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_linux_metadata_retrieval() {
        let tmp = tempfile::Builder::new()
            .prefix("diffscan_test")
            .tempfile()
            .unwrap();
        let path = tmp.path();

        let meta = get_metadata(path).unwrap();
        assert!(!meta.is_hidden);
        assert!(!meta.is_system);
        assert!(meta.permissions.is_some());
    }
}
