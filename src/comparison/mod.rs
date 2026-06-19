//! Folder and directory comparison engine for DiffScan.
//!
//! Provides features to compute the delta (added, removed, modified, and unchanged files)
//! between two directory trees.

use crate::cache::CacheManager;
use crate::config::ScannerConfig;
use crate::errors::{DiffScanError, Result};
use crate::hashing::{HashAlgorithm, hash_file};
use crate::scanner::Scanner;
use std::collections::{HashMap, HashSet};
use std::path::{Path, PathBuf};

/// Represents the result of comparing two directories.
#[derive(Debug, serde::Serialize, serde::Deserialize)]
pub struct FolderComparisonResult {
    /// List of absolute paths added in the target directory compared to the source directory.
    pub added: Vec<String>,
    /// List of absolute paths removed in the target directory compared to the source directory.
    pub removed: Vec<String>,
    /// List of absolute paths that exist in both directories but have different content.
    pub modified: Vec<String>,
    /// List of absolute paths that exist in both directories with identical content.
    pub unchanged: Vec<String>,
}

/// Compares two folders and reports added, removed, modified, and unchanged files.
///
/// It scans both folders using the provided `ScannerConfig`, computes relative paths to align
/// files, checks file size difference, and falls back to computing hashes (BLAKE3) to verify modification.
/// Can optionally use a `CacheManager` to look up or store file hashes.
pub fn compare_folders(
    old_dir: &Path,
    new_dir: &Path,
    scanner_config: ScannerConfig,
    cache: Option<&CacheManager>,
) -> Result<FolderComparisonResult> {
    let scanner = Scanner::new(scanner_config);

    let old_files = scanner.scan_paths(&[old_dir.to_path_buf()]);
    let new_files = scanner.scan_paths(&[new_dir.to_path_buf()]);

    let mut old_map = HashMap::new();
    for path in old_files {
        if let Ok(rel_path) = path.strip_prefix(old_dir) {
            old_map.insert(rel_path.to_path_buf(), path);
        }
    }

    let mut new_map = HashMap::new();
    for path in new_files {
        if let Ok(rel_path) = path.strip_prefix(new_dir) {
            new_map.insert(rel_path.to_path_buf(), path);
        }
    }

    let old_set: HashSet<&PathBuf> = old_map.keys().collect();
    let new_set: HashSet<&PathBuf> = new_map.keys().collect();

    let mut added = Vec::new();
    let mut removed = Vec::new();
    let mut modified = Vec::new();
    let mut unchanged = Vec::new();

    for &rel in new_set.difference(&old_set) {
        let abs_path = &new_map[rel];
        added.push(abs_path.to_string_lossy().to_string());
    }

    for &rel in old_set.difference(&new_set) {
        let abs_path = &old_map[rel];
        removed.push(abs_path.to_string_lossy().to_string());
    }

    let common: Vec<&&PathBuf> = old_set.intersection(&new_set).collect();

    for &rel in common {
        let old_abs = &old_map[rel];
        let new_abs = &new_map[rel];

        let old_meta = match std::fs::metadata(old_abs) {
            Ok(m) => m,
            Err(e) => {
                tracing::warn!("Could not read file metadata for {:?}: {}", old_abs, e);
                modified.push(new_abs.to_string_lossy().to_string());
                continue;
            }
        };
        let new_meta = match std::fs::metadata(new_abs) {
            Ok(m) => m,
            Err(e) => {
                tracing::warn!("Could not read file metadata for {:?}: {}", new_abs, e);
                modified.push(new_abs.to_string_lossy().to_string());
                continue;
            }
        };

        if old_meta.len() != new_meta.len() {
            modified.push(new_abs.to_string_lossy().to_string());
            continue;
        }

        let old_hash = get_file_hash(old_abs, &old_meta, cache)?;
        let new_hash = get_file_hash(new_abs, &new_meta, cache)?;

        if old_hash == new_hash {
            unchanged.push(new_abs.to_string_lossy().to_string());
        } else {
            modified.push(new_abs.to_string_lossy().to_string());
        }
    }

    added.sort();
    removed.sort();
    modified.sort();
    unchanged.sort();

    Ok(FolderComparisonResult {
        added,
        removed,
        modified,
        unchanged,
    })
}

/// Retrieves the BLAKE3 hash of a file, using the SQLite cache database if enabled/available.
/// If not found in cache, computes the hash, writes it to cache, and returns it.
fn get_file_hash(
    path: &Path,
    meta: &std::fs::Metadata,
    cache: Option<&CacheManager>,
) -> Result<String> {
    let size = meta.len();
    let mtime = meta.modified().ok();
    if let Some(h) = cache
        .zip(mtime)
        .and_then(|(c, t)| c.get_cached_hashes(path, size, t).ok().flatten())
        .and_then(|hashes| hashes.get("BLAKE3").cloned())
    {
        return Ok(h);
    }

    let computed = hash_file(path, &[HashAlgorithm::Blake3])?;
    let hash_val = computed
        .get(&HashAlgorithm::Blake3)
        .cloned()
        .ok_or_else(|| DiffScanError::Hash("BLAKE3 hash not found".to_string()))?;

    if let (Some(c), Some(t)) = (cache, mtime) {
        let mut h_map = HashMap::new();
        h_map.insert("BLAKE3".to_string(), hash_val.clone());
        let _ = c.store_hashes(path, size, t, &h_map);
    }

    Ok(hash_val)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::config::ScannerConfig;
    use std::fs;

    #[test]
    fn test_folder_comparison() {
        let tmp_old = tempfile::Builder::new()
            .prefix("diffscan_test_old")
            .tempdir()
            .unwrap();
        let tmp_new = tempfile::Builder::new()
            .prefix("diffscan_test_new")
            .tempdir()
            .unwrap();

        let old_dir = tmp_old.path();
        let new_dir = tmp_new.path();

        // Set up files in old directory
        fs::write(old_dir.join("unchanged.txt"), "same").unwrap();
        fs::write(old_dir.join("modified.txt"), "old content").unwrap();
        fs::write(old_dir.join("deleted.txt"), "gone").unwrap();

        // Set up files in new directory
        fs::write(new_dir.join("unchanged.txt"), "same").unwrap();
        fs::write(new_dir.join("modified.txt"), "new content").unwrap();
        fs::write(new_dir.join("added.txt"), "brand new").unwrap();

        let config = ScannerConfig::default();
        let res = compare_folders(old_dir, new_dir, config, None).unwrap();

        assert_eq!(res.added.len(), 1);
        assert!(res.added[0].ends_with("added.txt"));

        assert_eq!(res.removed.len(), 1);
        assert!(res.removed[0].ends_with("deleted.txt"));

        assert_eq!(res.modified.len(), 1);
        assert!(res.modified[0].ends_with("modified.txt"));

        assert_eq!(res.unchanged.len(), 1);
        assert!(res.unchanged[0].ends_with("unchanged.txt"));
    }
}
