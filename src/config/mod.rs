//! Configuration management for DiffScan.
//!
//! Provides the structured layout of configuration settings mapping to `diffscan.toml`,
//! along with default value initializations and file loading mechanisms.

use crate::errors::{DiffScanError, Result};
use serde::{Deserialize, Serialize};
use std::fs;
use std::path::Path;

/// Configuration options for the file scanner.
#[derive(Debug, Serialize, Deserialize, Clone)]
pub struct ScannerConfig {
    /// Whether to scan subdirectories recursively.
    #[serde(default = "default_true")]
    pub recursive: bool,
    /// Whether to include hidden files in the scan.
    #[serde(default = "default_false")]
    pub hidden: bool,
    /// Whether to include system files in the scan.
    #[serde(default = "default_false")]
    pub system: bool,
    /// Whether to follow symbolic links and junctions.
    #[serde(default = "default_false")]
    pub follow_links: bool,
    /// Optional minimum file size limit in bytes.
    pub min_size: Option<u64>,
    /// Optional maximum file size limit in bytes.
    pub max_size: Option<u64>,
    /// Optional list of allowed file extensions.
    pub extensions: Option<Vec<String>>,
    /// Optional list of path/file patterns to exclude.
    pub exclude: Option<Vec<String>>,
    /// Optional list of path/file patterns to include exclusively.
    pub include: Option<Vec<String>>,
}

/// Configuration options for the cryptographic hashing engine.
#[derive(Debug, Serialize, Deserialize, Clone)]
pub struct HashingConfig {
    /// The default hashing algorithm to use (e.g., BLAKE3, SHA-256, MD5).
    #[serde(default = "default_blake3")]
    pub algorithm: String,
    /// Whether to stream the file incrementally or load it completely.
    #[serde(default = "default_true")]
    pub incremental: bool,
}

/// Configuration options for the file similarity calculation engine.
#[derive(Debug, Serialize, Deserialize, Clone)]
pub struct SimilarityConfig {
    /// The similarity calculation mode (Exact, Binary, Chunk, Hash, Fuzzy).
    #[serde(default = "default_mode")]
    pub mode: String,
    /// The similarity threshold ratio between 0.0 and 1.0 (e.g. 90% is 0.90).
    #[serde(default = "default_threshold")]
    pub threshold: f64,
}

/// Configuration options for exporting results.
#[derive(Debug, Serialize, Deserialize, Clone)]
pub struct ExportConfig {
    /// Target export format (e.g. json, csv, html, xml, md).
    #[serde(default = "default_json")]
    pub format: String,
}

/// Configuration options for performance and concurrency settings.
#[derive(Debug, Serialize, Deserialize, Clone, Default)]
pub struct PerformanceConfig {
    /// Optional custom thread pool count limit for Rayon.
    pub threads: Option<usize>,
}

/// Configuration options for the SQLite-backed hash cache database.
#[derive(Debug, Serialize, Deserialize, Clone)]
pub struct CacheConfig {
    /// Whether cache lookup and storage is enabled.
    #[serde(default = "default_true")]
    pub enabled: bool,
    /// Optional custom filepath for the SQLite database.
    pub path: Option<String>,
}

/// Configuration options for diagnostics and logging levels.
#[derive(Debug, Serialize, Deserialize, Clone)]
pub struct LoggingConfig {
    /// Active logging level filter (e.g. error, warn, info, debug, trace, off).
    #[serde(default = "default_info")]
    pub level: String,
}

/// The complete structured configuration representation matching a `diffscan.toml` file.
#[derive(Debug, Serialize, Deserialize, Clone, Default)]
pub struct DiffScanConfig {
    /// Scanner configurations section.
    #[serde(default)]
    pub scanner: ScannerConfig,
    /// Hashing engine configurations section.
    #[serde(default)]
    pub hashing: HashingConfig,
    /// Similarity engine configurations section.
    #[serde(default)]
    pub similarity: SimilarityConfig,
    /// Results exporting configurations section.
    #[serde(default)]
    pub export: ExportConfig,
    /// Thread pool and hardware utilization settings.
    #[serde(default)]
    pub performance: PerformanceConfig,
    /// Caching configurations section.
    #[serde(default)]
    pub cache: CacheConfig,
    /// Diagnostic logging settings.
    #[serde(default)]
    pub logging: LoggingConfig,
}

fn default_true() -> bool {
    true
}
fn default_false() -> bool {
    false
}
fn default_blake3() -> String {
    "BLAKE3".to_string()
}
fn default_mode() -> String {
    "Fuzzy".to_string()
}
fn default_threshold() -> f64 {
    0.90
}
fn default_json() -> String {
    "json".to_string()
}
fn default_info() -> String {
    "info".to_string()
}

impl Default for ScannerConfig {
    fn default() -> Self {
        Self {
            recursive: true,
            hidden: false,
            system: false,
            follow_links: false,
            min_size: None,
            max_size: None,
            extensions: None,
            exclude: None,
            include: None,
        }
    }
}

impl Default for HashingConfig {
    fn default() -> Self {
        Self {
            algorithm: default_blake3(),
            incremental: true,
        }
    }
}

impl Default for SimilarityConfig {
    fn default() -> Self {
        Self {
            mode: default_mode(),
            threshold: default_threshold(),
        }
    }
}

impl Default for ExportConfig {
    fn default() -> Self {
        Self {
            format: default_json(),
        }
    }
}

impl Default for CacheConfig {
    fn default() -> Self {
        Self {
            enabled: true,
            path: None,
        }
    }
}

impl Default for LoggingConfig {
    fn default() -> Self {
        Self {
            level: default_info(),
        }
    }
}

impl DiffScanConfig {
    /// Loads and parses the configuration from a TOML format file.
    /// Returns error if the file cannot be read or contains invalid syntax.
    pub fn load_from_file(path: &Path) -> Result<Self> {
        let content = fs::read_to_string(path).map_err(|e| DiffScanError::Io {
            path: path.to_path_buf(),
            source: e,
        })?;
        let config: Self = toml::from_str(&content)
            .map_err(|e| DiffScanError::Config(format!("Failed to parse config file: {}", e)))?;
        Ok(config)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_config_defaults() {
        let config = DiffScanConfig::default();
        assert!(config.scanner.recursive);
        assert!(!config.scanner.hidden);
        assert_eq!(config.hashing.algorithm, "BLAKE3");
        assert!(config.cache.enabled);
    }
}
