//! # DiffScan
//!
//! A high-performance, cross-platform file comparison, duplicate detection, similarity analysis,
//! integrity verification, and folder comparison engine written in Rust.
//!
//! Developed to process enterprise-scale datasets (millions of files) efficiently with zero-allocation streaming paths
//! and thread-safe SQLite-backed caching.
//!
//! ## Installation
//!
//! To install the CLI application directly from GitHub:
//!
//! ```bash
//! cargo install --git https://github.com/muhammad-fiaz/diffscan
//! ```
//!
//! ## Library Usage
//!
//! Add `diffscan` to your cargo dependencies or build it locally.
//!
//! Here is a quick example of finding duplicate files within a set of directories:
//!
//! ```rust
//! use diffscan::config::ScannerConfig;
//! use diffscan::scanner::Scanner;
//! use diffscan::metadata::collect_metadata;
//! use diffscan::duplicates::find_duplicates;
//! use diffscan::hashing::HashAlgorithm;
//! use std::path::PathBuf;
//!
//! # fn main() -> Result<(), Box<dyn std::error::Error>> {
//! // Configure and run directory scanner
//! let scanner_config = ScannerConfig::default();
//! let scanner = Scanner::new(scanner_config);
//! let paths = scanner.scan_paths(&[PathBuf::from("src")]);
//!
//! // Collect metadata
//! let mut file_results = Vec::new();
//! for p in paths {
//!     if let Ok(meta) = collect_metadata(&p) {
//!         file_results.push(meta);
//!     }
//! }
//!
//! // Find duplicate groups (identical content) using BLAKE3
//! let duplicates = find_duplicates(&mut file_results, HashAlgorithm::Blake3, None)?;
//! println!("Found {} duplicate groups.", duplicates.len());
//! # Ok(())
//! # }
//! ```
//!
//! ## CLI Usage
//!
//! DiffScan can be run as a command-line tool.
//!
//! ### Scan a Directory
//! ```bash
//! diffscan scan ./my_folder
//! ```
//!
//! ### Find Duplicates
//! ```bash
//! diffscan duplicates ./my_folder
//! ```
//!
//! ### Fuzzy Similarity Analysis
//! Find files that are 90% or more similar (e.g. text logs or slightly modified papers):
//! ```bash
//! diffscan similar --similarity 90 ./my_folder
//! ```
//!
//! ### Compare Folders
//! View differences (added, removed, modified, unchanged files) between two directories:
//! ```bash
//! diffscan folder ./old_folder ./new_folder
//! ```
//!
//! ### Hash Files
//! Compute multiple cryptographic checksums for a file:
//! ```bash
//! diffscan hash --algos sha256,blake3,md5 ./file.txt
//! ```
//!
//! ### Export Results
//! Save scan outputs to JSON, CSV, XML, HTML, or Markdown:
//! ```bash
//! diffscan scan ./my_folder --json results.json --csv results.csv --html report.html
//! ```

pub mod cache;
pub mod cli;
pub mod comparison;
pub mod config;
pub mod core;
pub mod duplicates;
pub mod errors;
pub mod export;
pub mod hashing;
pub mod metadata;
pub mod platform;
pub mod reporting;
pub mod scanner;
pub mod similarity;
pub mod utils;
