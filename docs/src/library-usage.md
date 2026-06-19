# Library Usage

DiffScan is fully decoupled and can be integrated into your Rust codebase as a regular library.

## Quick Start Example

Here is how you can recursively scan a directory, extract metadata from files, and identify identical duplicate files programmatically:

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

## Running Folder Comparison

```rust
use diffscan::comparison::compare_folders;
use diffscan::config::ScannerConfig;

fn check_differences() {
    let old_dir = std::path::Path::new("old_version");
    let new_dir = std::path::Path::new("new_version");
    
    let res = compare_folders(old_dir, new_dir, ScannerConfig::default(), None).unwrap();
    println!("Added files: {:?}", res.added);
    println!("Removed files: {:?}", res.removed);
    println!("Modified files: {:?}", res.modified);
}
```
