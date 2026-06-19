//! File metadata parsing and collection engine for DiffScan.
//!
//! Exposes structures to hold system-independent fields (name, path, size, MIME type)
//! along with target-specific platform parameters (hidden/system flags, file owners, permissions).

use crate::errors::{DiffScanError, Result};
use crate::platform::{PlatformMetadata, get_platform_metadata};
use chrono::{DateTime, Utc};
use serde::{Deserialize, Serialize};
use std::path::Path;

/// Structured representation of all gathered metadata and status metrics of a file.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct FileResult {
    /// Unique identifier for the file (corresponds to the absolute path).
    pub id: String,
    /// Active processing status (e.g. Unprocessed, Duplicate, Similar, Unique, Failed).
    pub status: String,
    /// Absolute or relative path representation of the file.
    pub path: String,
    /// File base name.
    pub name: String,
    /// Optional file extension.
    pub extension: Option<String>,
    /// File size in bytes.
    pub size: u64,
    /// Optional date and time of file creation.
    pub created_at: Option<DateTime<Utc>>,
    /// Optional date and time of last modification.
    pub modified_at: Option<DateTime<Utc>>,
    /// Optional date and time of last access.
    pub accessed_at: Option<DateTime<Utc>>,
    /// Guessed MIME media type representation.
    pub mime_type: String,
    /// Calculated cryptographic digests for the file content.
    pub hashes: std::collections::HashMap<String, String>,
    /// Calculated similarity score ratio (0.0 to 1.0) if checked in similarity mode.
    pub similarity_score: Option<f64>,
    /// Optional duplicate/similarity group identifier name.
    pub duplicate_group: Option<String>,
    /// Target-specific platform attribute overrides.
    pub metadata: PlatformMetadata,
}

/// Collects detailed standard filesystem and platform-specific metadata for the specified file path.
///
/// Converts file timestamps to UTC, resolves extensions, guesses MIME type, and gathers platform-specific attributes.
pub fn collect_metadata(path: &Path) -> Result<FileResult> {
    let std_meta = std::fs::symlink_metadata(path).map_err(|e| DiffScanError::Io {
        path: path.to_path_buf(),
        source: e,
    })?;

    let name = path
        .file_name()
        .map(|n| n.to_string_lossy().to_string())
        .unwrap_or_default();

    let extension = path.extension().map(|e| e.to_string_lossy().to_string());

    let size = std_meta.len();

    let created_at = std_meta.created().ok().map(DateTime::<Utc>::from);
    let modified_at = std_meta.modified().ok().map(DateTime::<Utc>::from);
    let accessed_at = std_meta.accessed().ok().map(DateTime::<Utc>::from);

    let mime_type = mime_guess::from_path(path)
        .first_or_octet_stream()
        .to_string();

    let platform_meta = get_platform_metadata(path)?;
    let id = path.to_string_lossy().to_string();

    Ok(FileResult {
        id: id.clone(),
        status: "Unprocessed".to_string(),
        path: id,
        name,
        extension,
        size,
        created_at,
        modified_at,
        accessed_at,
        mime_type,
        hashes: std::collections::HashMap::new(),
        similarity_score: None,
        duplicate_group: None,
        metadata: platform_meta,
    })
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::io::Write;
    use tempfile::NamedTempFile;

    #[test]
    fn test_collect_metadata_basic() {
        let mut tmp = NamedTempFile::new().unwrap();
        writeln!(tmp, "hello test metadata").unwrap();
        let path = tmp.path();

        let meta = collect_metadata(path).unwrap();
        assert_eq!(
            meta.name,
            path.file_name().unwrap().to_string_lossy().to_string()
        );
        assert!(meta.size > 0);
        assert_eq!(meta.status, "Unprocessed");
    }
}
