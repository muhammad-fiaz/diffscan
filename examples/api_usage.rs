use diffscan::config::ScannerConfig;
use diffscan::duplicates::find_duplicates;
use diffscan::hashing::HashAlgorithm;
use diffscan::metadata::collect_metadata;
use diffscan::scanner::Scanner;
use std::path::PathBuf;

fn main() -> Result<(), Box<dyn std::error::Error>> {
    println!("=== DiffScan API Usage Example ===");

    // Initialize scanner config
    let config = ScannerConfig {
        recursive: true,
        hidden: false,
        system: false,
        follow_links: false,
        min_size: None,
        max_size: None,
        extensions: None,
        exclude: None,
        include: None,
    };

    let scanner = Scanner::new(config);
    // Scan the current directory
    let paths = scanner.scan_paths(&[PathBuf::from(".")]);
    println!("Found {} files to process.", paths.len());

    // Gather metadata for first 10 files
    let mut file_results = Vec::new();
    for p in paths.iter().take(10) {
        if let Ok(meta) = collect_metadata(p) {
            file_results.push(meta);
        }
    }

    println!("Collected metadata for {} files.", file_results.len());

    // Detect duplicates using BLAKE3
    let duplicate_groups = find_duplicates(&mut file_results, HashAlgorithm::Blake3, None)?;
    println!(
        "Completed duplicate analysis. Found {} groups.",
        duplicate_groups.len()
    );

    Ok(())
}
