//! Platform abstraction layers for DiffScan.
//!
//! Integrates targets conditionally (Windows, Linux, macOS) to gather operating-system
//! specific attributes such as permissions, ownership, hidden flags, and system descriptors.

use crate::errors::Result;
use std::path::Path;

#[cfg(target_os = "linux")]
mod linux;
#[cfg(target_os = "macos")]
mod macos;
#[cfg(target_os = "windows")]
mod windows;

/// Target-specific file attributes compiled conditionally based on host OS.
#[derive(Debug, Clone, serde::Serialize, serde::Deserialize)]
pub struct PlatformMetadata {
    /// True if the file is marked hidden. On Unix-like systems, matches paths beginning with `.`.
    pub is_hidden: bool,
    /// True if the file has system attributes (Windows-only, false on Unix).
    pub is_system: bool,
    /// True if the file is marked read-only.
    pub is_readonly: bool,
    /// Optional file owner identifier (UID string on Unix targets, None on Windows).
    pub owner: Option<String>,
    /// System permission description (rwxrwxrwx on Unix, ReadOnly/ReadWrite/Directory/Archive attributes on Windows).
    pub permissions: Option<String>,
}

/// Retrieves target-specific filesystem attributes (system, hidden flags, owner, and perm masks) for the given path.
pub fn get_platform_metadata(path: &Path) -> Result<PlatformMetadata> {
    #[cfg(target_os = "windows")]
    {
        windows::get_metadata(path)
    }
    #[cfg(target_os = "linux")]
    {
        linux::get_metadata(path)
    }
    #[cfg(target_os = "macos")]
    {
        macos::get_metadata(path)
    }
    #[cfg(not(any(target_os = "windows", target_os = "linux", target_os = "macos")))]
    {
        Ok(PlatformMetadata {
            is_hidden: path
                .file_name()
                .map(|n| n.to_string_lossy().starts_with('.'))
                .unwrap_or(false),
            is_system: false,
            is_readonly: false,
            owner: None,
            permissions: None,
        })
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_platform_metadata_retrieval() {
        let tmp = tempfile::Builder::new()
            .prefix("diffscan_test")
            .tempfile()
            .unwrap();
        let path = tmp.path();

        let meta = get_platform_metadata(path).unwrap();
        assert!(!meta.is_hidden);
        assert!(!meta.is_system);
    }
}
