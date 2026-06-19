<div align="center">

# DiffScan

<a href="https://muhammad-fiaz.github.io/DiffScan/"><img src="https://img.shields.io/badge/docs-muhammad--fiaz.github.io-blue" alt="Documentation"></a>
<a href="https://www.rust-lang.org/"><img src="https://img.shields.io/badge/Rust-2024_Edition-orange.svg" alt="Rust Version"></a>
<a href="https://github.com/muhammad-fiaz/diffscan"><img src="https://img.shields.io/github/stars/muhammad-fiaz/diffscan" alt="GitHub stars"></a>
<a href="https://github.com/muhammad-fiaz/diffscan/issues"><img src="https://img.shields.io/github/issues/muhammad-fiaz/diffscan" alt="GitHub issues"></a>
<a href="https://github.com/muhammad-fiaz/diffscan/pulls"><img src="https://img.shields.io/github/issues-pr/muhammad-fiaz/diffscan" alt="GitHub pull requests"></a>
<a href="https://github.com/muhammad-fiaz/diffscan"><img src="https://img.shields.io/github/last-commit/muhammad-fiaz/diffscan" alt="GitHub last commit"></a>
<a href="https://github.com/muhammad-fiaz/diffscan"><img src="https://img.shields.io/github/license/muhammad-fiaz/diffscan" alt="License"></a>
<a href="https://github.com/muhammad-fiaz/diffscan/actions/workflows/ci.yml"><img src="https://github.com/muhammad-fiaz/diffscan/actions/workflows/ci.yml/badge.svg" alt="CI"></a>
<img src="https://img.shields.io/badge/platforms-linux%20%7C%20windows%20%7C%20macos-blue" alt="Supported Platforms">
<a href="https://github.com/muhammad-fiaz/diffscan/releases/latest"><img src="https://img.shields.io/github/v/release/muhammad-fiaz/diffscan?label=Latest%20Release&style=flat-square" alt="Latest Release"></a>
<a href="https://pay.muhammadfiaz.com"><img src="https://img.shields.io/badge/Sponsor-pay.muhammadfiaz.com-ff69b4?style=flat&logo=heart" alt="Sponsor"></a>
<a href="https://github.com/sponsors/muhammad-fiaz"><img src="https://img.shields.io/badge/Sponsor-💖-pink?style=social&logo=github" alt="GitHub Sponsors"></a>
<a href="https://hits.sh/muhammad-fiaz/diffscan/"><img src="https://hits.sh/muhammad-fiaz/diffscan.svg?label=Visitors&extraCount=0&color=green" alt="Repo Visitors"></a>

<p><em>A fast, high-performance cross-platform file comparison, duplicate detection, similarity analysis, integrity verification, and folder comparison engine.</em></p>

<b><a href="https://muhammad-fiaz.github.io/DiffScan/">Documentation</a> |
<a href="https://muhammad-fiaz.github.io/DiffScan/diffscan">API Reference</a> |
<a href="CONTRIBUTING.md">Contributing</a></b>

</div>

A production-grade, high-performance cross-platform file comparison, duplicate detection, similarity analysis, integrity verification, and folder comparison engine, designed with a clean, intuitive, and developer-friendly API.

**⭐️ If you love `DiffScan`, make sure to give it a star! ⭐️**

---

<details>
<summary><strong>Table of Contents</strong> (click to expand)</summary>

- [Prerequisites \& Supported Platforms](#prerequisites--supported-platforms)
- [Features of DiffScan](#features-of-diffscan)
- [Installation](#installation)
  - [Install via Cargo](#install-via-cargo-recommended-cli-installation)
  - [Build from Source](#build-from-source)
- [Library Usage](#library-usage)
- [CLI Usage](#cli-usage)
  - [Direct File Comparison](#direct-file-comparison)
  - [Folder Comparison](#folder-comparison)
  - [Duplicate Detection](#duplicate-detection)
  - [Similarity Scanning](#similarity-scanning)
  - [Hash Computation](#hash-computation)
- [Configuration](#configuration)
- [Export Formats](#export-formats)
- [License](#license)

</details>

---

<details>
<summary><strong>Features of DiffScan</strong> (click to expand)</summary>

| Feature | Description |
|---------|-------------|
| **Direct File Comparison** | Match files using byte-aligned, block-level, or fuzzy similarity metrics. |
| **Exact Duplicate Detection** | Identify duplicates using file size, fast prefix hashing (first 4KB), and full verification (BLAKE3/SHA256/SHA512). |
| **Fuzzy Similarity Engine** | Group files with minor revisions or edits using MinHash signatures of byte n-grams and Locality Sensitive Hashing (LSH) for sub-quadratic performance scaling. |
| **Folder Comparison** | Compare folder layouts (Source vs Target) to isolate added, removed, modified, and unchanged paths. |
| **Robust Caching** | Optional SQLite-backed metadata cache reusing hashes on unchanged files, automatically invalidating stale items. |
| **Zero Format Restrictions** | Operates on raw byte streams (Images, Documents, Source code, Executables, VM Images, etc.). |
| **Multiple Export Interfaces** | Generate premium HTML dashboards, JSON APIs, CSV data dumps, Markdown summaries, and XML feeds. |

</details>

---

<details>
<summary><strong>Prerequisites & Supported Platforms</strong> (click to expand)</summary>

<br>

## Prerequisites

Before installing DiffScan, ensure you have:
- **Rust Toolchain**: v1.85.0+ (supports Rust 2024 Edition)

---

## Supported Platforms

DiffScan supports a wide range of platforms and architectures:
- **Windows 10+ / 11+** (Uses FILE_ATTRIBUTE queries)
- **Linux** (POSIX systems)
- **macOS** (UNIX systems)

</details>

---

## Installation

### Install via Cargo (Recommended CLI Installation)
Ensure you have the Rust toolchain installed. You can install the `diffscan` executable directly from the GitHub repository using:

```bash
cargo install --git https://github.com/muhammad-fiaz/diffscan
```

### Build from Source
```bash
git clone https://github.com/muhammad-fiaz/diffscan.git
cd diffscan
cargo build --release
```
The compiled binary will be located at `target/release/diffscan`.

---

## Library Usage

To use `diffscan` as a modular library in your Rust project, reference it in your dependencies:

```rust
use diffscan::config::ScannerConfig;
use diffscan::scanner::Scanner;
use diffscan::metadata::collect_metadata;
use diffscan::duplicates::find_duplicates;
use diffscan::hashing::HashAlgorithm;
use std::path::PathBuf;

fn main() -> Result<(), Box<dyn std::error::Error>> {
    // 1. Initialize scanner with standard configuration
    let config = ScannerConfig::default();
    let scanner = Scanner::new(config);

    // 2. Scan folders recursively
    let paths = scanner.scan_paths(&[PathBuf::from("./src")]);
    println!("Scanned {} files.", paths.len());

    // 3. Collect metadata
    let mut file_results: Vec<_> = paths
        .iter()
        .filter_map(|p| collect_metadata(p).ok())
        .collect();

    // 4. Locate identical duplicate files using BLAKE3
    let duplicate_groups = find_duplicates(&mut file_results, HashAlgorithm::Blake3, None)?;
    for (i, group) in duplicate_groups.iter().enumerate() {
        println!("Duplicate Group #{}: {:?}", i + 1, group);
    }

    Ok(())
}
```

---

## CLI Usage

### Direct File Comparison
Compare multiple files to assess similarity percentage:
```bash
diffscan compare report-v1.docx report-v2.docx
```

### Folder Comparison
Compare folder layouts (Source vs Target):
```bash
diffscan folder /path/to/old /path/to/new
```

### Duplicate Detection
Scan a directory and identify duplicate groups:
```bash
diffscan duplicates /path/to/scan
```

### Similarity Scanning
Locate similar files matching a threshold (e.g. 90%):
```bash
diffscan similar --similarity 90.0 /path/to/scan
```

### Hash Computation
Compute specific hashes for one or more files:
```bash
diffscan hash --algos md5,sha256,blake3 file.zip
```

---

## Configuration

You can customize scanning defaults by placing a `diffscan.toml` file in the working directory:

```toml
[scanner]
recursive = true
hidden = false
system = false
follow_links = false
# min_size = 1024
# max_size = 1073741824

[hashing]
algorithm = "BLAKE3"
incremental = true

[similarity]
mode = "Fuzzy"
threshold = 0.90

[cache]
enabled = true
```

---

## Export Formats

Export scan results using the global formatting flags:
```bash
diffscan scan --json report.json --html report.html /path/to/scan
```

---

## License

This project is licensed under the MIT License. See [LICENSE](LICENSE) for details.
