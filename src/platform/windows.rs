//! Windows-specific implementation of platform metadata retrieval.

use crate::errors::{DiffScanError, Result};
use std::fs;
use std::os::windows::fs::MetadataExt;
use std::path::Path;

/// Retrieves Windows-specific file attributes and metadata (e.g. system, hidden, readonly attributes).
pub fn get_metadata(path: &Path) -> Result<super::PlatformMetadata> {
    let metadata = fs::symlink_metadata(path).map_err(|e| DiffScanError::Io {
        path: path.to_path_buf(),
        source: e,
    })?;

    let attrs = metadata.file_attributes();
    let is_hidden = (attrs & 0x2) != 0; // FILE_ATTRIBUTE_HIDDEN
    let is_system = (attrs & 0x4) != 0; // FILE_ATTRIBUTE_SYSTEM
    let is_readonly = (attrs & 0x1) != 0; // FILE_ATTRIBUTE_READONLY

    let mut perm_parts = Vec::new();
    if is_readonly {
        perm_parts.push("ReadOnly");
    } else {
        perm_parts.push("ReadWrite");
    }
    if (attrs & 0x20) != 0 {
        perm_parts.push("Archive");
    }
    if (attrs & 0x10) != 0 {
        perm_parts.push("Directory");
    }
    if (attrs & 0x400) != 0 {
        perm_parts.push("ReparsePoint");
    }

    Ok(super::PlatformMetadata {
        is_hidden,
        is_system,
        is_readonly,
        owner: None,
        permissions: Some(perm_parts.join("|")),
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_windows_metadata_retrieval() {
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
