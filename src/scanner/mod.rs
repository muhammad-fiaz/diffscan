//! Directory traversal and file scanning facilities for DiffScan.
//!
//! Provides the core filesystem crawler that recursively traverses directories,
//! handles links/junctions, ignores system/hidden files, and filters paths by size or extension.

use crate::config::ScannerConfig;
use crate::platform::get_platform_metadata;
use std::path::{Path, PathBuf};
use walkdir::{DirEntry, WalkDir};

/// Recursive directory and file scanner.
pub struct Scanner {
    config: ScannerConfig,
}

impl Scanner {
    /// Initializes a new Scanner instance with the provided scanner configuration.
    pub fn new(config: ScannerConfig) -> Self {
        Self { config }
    }

    /// Walk directories and collect matching file paths.
    pub fn scan_paths(&self, paths: &[PathBuf]) -> Vec<PathBuf> {
        let mut files = Vec::new();
        for root in paths {
            if !root.exists() {
                tracing::warn!("Target path does not exist: {:?}", root);
                continue;
            }
            if root.is_file() {
                if self.should_include_file(root) {
                    files.push(root.clone());
                }
                continue;
            }

            let mut walker = WalkDir::new(root).follow_links(self.config.follow_links);

            if !self.config.recursive {
                walker = walker.max_depth(1);
            }

            let iterator = walker
                .into_iter()
                .filter_entry(|entry| self.should_traverse_dir(entry));

            for entry_res in iterator {
                match entry_res {
                    Ok(entry) => {
                        let path = entry.path();
                        if entry.file_type().is_file() && self.should_include_file(path) {
                            files.push(path.to_path_buf());
                        }
                    }
                    Err(e) => {
                        tracing::error!("Scanner directory traversal error: {}", e);
                    }
                }
            }
        }
        files
    }

    /// Helper to determine whether a directory entry should be traversed.
    ///
    /// Evaluates hidden status, system status, and active exclusion patterns.
    fn should_traverse_dir(&self, entry: &DirEntry) -> bool {
        let path = entry.path();

        // Check if directory is hidden
        if !self.config.hidden {
            if let Ok(meta) = get_platform_metadata(path) {
                if meta.is_hidden {
                    return false;
                }
            } else {
                let name = entry.file_name().to_string_lossy();
                if name.starts_with('.') && name != "." && name != ".." {
                    return false;
                }
            }
        }

        // Check system status
        if !self.config.system
            && let Ok(meta) = get_platform_metadata(path)
            && meta.is_system
        {
            return false;
        }

        // Check exclusions
        if let Some(ref excludes) = self.config.exclude {
            let path_str = path.to_string_lossy();
            let name = entry.file_name().to_string_lossy();
            for pattern in excludes {
                if path_str.contains(pattern) || name.contains(pattern) {
                    return false;
                }
            }
        }

        true
    }

    /// Checks if a file matches size bounds, extensions, exclusions, and inclusions.
    fn should_include_file(&self, path: &Path) -> bool {
        let metadata = match std::fs::symlink_metadata(path) {
            Ok(m) => m,
            Err(e) => {
                tracing::warn!("Could not read file metadata for {:?}: {}", path, e);
                return false;
            }
        };

        // Size filters
        let size = metadata.len();
        if let Some(min) = self.config.min_size
            && size < min
        {
            return false;
        }
        if let Some(max) = self.config.max_size
            && size > max
        {
            return false;
        }

        // Hidden checks
        if !self.config.hidden {
            if let Ok(meta) = get_platform_metadata(path) {
                if meta.is_hidden {
                    return false;
                }
            } else {
                let name = path
                    .file_name()
                    .map(|n| n.to_string_lossy())
                    .unwrap_or_default();
                if name.starts_with('.') {
                    return false;
                }
            }
        }

        // System checks
        if !self.config.system
            && let Ok(meta) = get_platform_metadata(path)
            && meta.is_system
        {
            return false;
        }

        // Extensions check (case insensitive)
        if let Some(ref ext_list) = self.config.extensions {
            let file_ext = path.extension().map(|e| e.to_string_lossy().to_lowercase());

            match file_ext {
                Some(ext) => {
                    let mut found = false;
                    for target in ext_list {
                        let target_clean = target.trim_start_matches('.').to_lowercase();
                        if ext == target_clean {
                            found = true;
                            break;
                        }
                    }
                    if !found {
                        return false;
                    }
                }
                None => {
                    return false;
                }
            }
        }

        // Exclusions check
        if let Some(ref excludes) = self.config.exclude {
            let path_str = path.to_string_lossy();
            let name = path
                .file_name()
                .map(|n| n.to_string_lossy().to_string())
                .unwrap_or_default();
            for pattern in excludes {
                if path_str.contains(pattern) || name.contains(pattern) {
                    return false;
                }
            }
        }

        // Inclusions check
        if let Some(ref includes) = self.config.include {
            let path_str = path.to_string_lossy();
            let name = path
                .file_name()
                .map(|n| n.to_string_lossy().to_string())
                .unwrap_or_default();
            let mut matches_include = false;
            for pattern in includes {
                if path_str.contains(pattern) || name.contains(pattern) {
                    matches_include = true;
                    break;
                }
            }
            if !matches_include {
                return false;
            }
        }

        true
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::fs;

    #[test]
    fn test_scanner_filters() {
        let tmp = tempfile::Builder::new()
            .prefix("diffscan_test")
            .tempdir()
            .unwrap();
        let root = tmp.path();

        let path_txt = root.join("test.txt");
        let path_rs = root.join("test.rs");

        fs::write(&path_txt, "txt file").unwrap();
        fs::write(&path_rs, "rs file").unwrap();

        // 1. Scan with extension filter
        let config = ScannerConfig {
            extensions: Some(vec!["rs".to_string()]),
            ..Default::default()
        };
        let scanner = Scanner::new(config);
        let paths = scanner.scan_paths(&[root.to_path_buf()]);
        assert_eq!(paths.len(), 1);
        assert_eq!(paths[0].file_name().unwrap().to_str().unwrap(), "test.rs");
    }
}
