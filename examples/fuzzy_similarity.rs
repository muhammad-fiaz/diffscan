use diffscan::config::ScannerConfig;
use diffscan::metadata::collect_metadata;
use diffscan::scanner::Scanner;
use diffscan::similarity::{SimilarityMode, find_similarity_groups};
use std::path::PathBuf;

fn main() -> Result<(), Box<dyn std::error::Error>> {
    println!("=== DiffScan Fuzzy Similarity Clustering Example ===");

    let config = ScannerConfig::default();
    let scanner = Scanner::new(config);

    // Scan src directory
    let paths = scanner.scan_paths(&[PathBuf::from("src")]);
    if paths.is_empty() {
        println!("No files found in 'src'.");
        return Ok(());
    }

    let mut file_results = Vec::new();
    for p in &paths {
        if let Ok(meta) = collect_metadata(p) {
            file_results.push(meta);
        }
    }

    println!(
        "Scanning {} files for similarity groups...",
        file_results.len()
    );

    // Cluster files that are 90% or more similar using MinHash & LSH
    let threshold = 0.90;
    let mode = SimilarityMode::Fuzzy;
    let groups = find_similarity_groups(&mut file_results, mode, threshold)?;

    println!("Found {} similarity groups.", groups.len());
    for (i, group) in groups.iter().enumerate() {
        println!(
            "Group #{}: (Average Similarity: {:.2}%)",
            i + 1,
            group.average_similarity * 100.0
        );
        for file in &group.files {
            println!("  * {}", file);
        }
    }

    Ok(())
}
