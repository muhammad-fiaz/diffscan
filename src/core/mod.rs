//! Core orchestration engine for DiffScan.
//!
//! Ties together the command line interface, configuration loader, directory scanner,
//! hashing pipelines, caching layer, duplicate and similarity matching algorithms, and exporters.

use crate::cache::CacheManager;
use crate::cli::{Cli, Commands};
use crate::comparison::compare_folders;
use crate::config::{DiffScanConfig, ScannerConfig};
use crate::duplicates::find_duplicates;
use crate::errors::{DiffScanError, Result};
use crate::export::{ExportFilter, export_results};
use crate::hashing::{HashAlgorithm, hash_file};
use crate::metadata::{FileResult, collect_metadata};
use crate::reporting::{ScanStats, print_folder_comparison_report, print_scan_report};
use crate::scanner::Scanner;
use crate::similarity::{SimilarityMode, compare_files, find_similarity_groups};

use rayon::prelude::*;
use std::path::{Path, PathBuf};
use std::time::Instant;

/// Executes the DiffScan CLI application logic.
///
/// Handles thread pool setup, configuration loading, SQLite cache connection,
/// subcommand routing, scanning, duplicates/similarity checking, reporting, and exporting.
pub fn execute_app(cli: Cli) -> Result<()> {
    // 1. Setup Rayon thread pool if requested
    if let Some(threads) = cli.threads {
        rayon::ThreadPoolBuilder::new()
            .num_threads(threads)
            .build_global()
            .map_err(|e| {
                DiffScanError::Config(format!("Failed to configure thread pool: {}", e))
            })?;
    }

    // 2. Load Configuration File
    let config = if let Some(ref config_path) = cli.config {
        DiffScanConfig::load_from_file(config_path)?
    } else {
        let default_config = Path::new("diffscan.toml");
        if default_config.exists() {
            DiffScanConfig::load_from_file(default_config)?
        } else {
            DiffScanConfig::default()
        }
    };

    // 3. Setup SQLite Cache Connection
    let cache_db_path = cli.cache_db.clone().or_else(|| {
        if config.cache.enabled && !cli.disable_cache {
            Some(PathBuf::from("diffscan_cache.db"))
        } else {
            None
        }
    });

    let cache = if let Some(ref path) = cache_db_path {
        if !cli.disable_cache {
            Some(CacheManager::open_or_create(path)?)
        } else {
            None
        }
    } else {
        None
    };

    // 4. Build scanner configuration
    let scanner_config = ScannerConfig {
        recursive: cli.recursive.unwrap_or(config.scanner.recursive),
        hidden: cli.hidden || config.scanner.hidden,
        system: cli.system || config.scanner.system,
        follow_links: cli.follow_links || config.scanner.follow_links,
        min_size: cli.min_size.or(config.scanner.min_size),
        max_size: cli.max_size.or(config.scanner.max_size),
        extensions: cli.extensions.clone().or(config.scanner.extensions),
        exclude: cli.exclude.clone().or(config.scanner.exclude),
        include: cli.include.clone().or(config.scanner.include),
    };

    let hash_algorithm = cli
        .hash
        .parse::<HashAlgorithm>()
        .or_else(|_| config.hashing.algorithm.parse::<HashAlgorithm>())
        .map_err(|_| DiffScanError::Config(format!("Unsupported hash algorithm: {}", cli.hash)))?;

    let similarity_mode = config
        .similarity
        .mode
        .parse::<SimilarityMode>()
        .map_err(|_| {
            DiffScanError::Config(format!(
                "Unsupported similarity mode: {}",
                config.similarity.mode
            ))
        })?;
    let similarity_threshold = cli.similarity / 100.0;

    let start_time = Instant::now();

    match &cli.command {
        Commands::Compare { files } => {
            if files.len() < 2 {
                return Err(DiffScanError::Cli(
                    "At least two files must be specified for comparison".to_string(),
                ));
            }
            println!("Comparing files directly...");
            for i in 0..files.len() {
                for j in (i + 1)..files.len() {
                    let score = compare_files(&files[i], &files[j], similarity_mode)?;
                    println!(
                        "  {:?} <-> {:?} | Similarity: {:.2}%",
                        files[i].file_name().unwrap_or_default(),
                        files[j].file_name().unwrap_or_default(),
                        score * 100.0
                    );
                }
            }
        }
        Commands::Scan { folders } => {
            println!("Scanning folders recursively: {:?}", folders);
            let scanner = Scanner::new(scanner_config);
            let paths = scanner.scan_paths(folders);

            let file_results: Vec<FileResult> = paths
                .par_iter()
                .map(|p| collect_metadata(p))
                .filter_map(|r| r.ok())
                .collect();

            println!("Scanned {} files successfully.", file_results.len());
            for f in &file_results {
                println!("  {} (Size: {} bytes, Path: {})", f.name, f.size, f.path);
            }

            handle_exports(&file_results, &cli)?;
        }
        Commands::Folder { old_dir, new_dir } => {
            println!(
                "Comparing folders:\n  Source (Old): {:?}\n  Target (New): {:?}",
                old_dir, new_dir
            );
            let res = compare_folders(old_dir, new_dir, scanner_config, cache.as_ref())?;
            print_folder_comparison_report(&res, start_time.elapsed());

            if !res.added.is_empty() {
                println!("\nAdded Files:");
                for p in &res.added {
                    println!("  + {}", p);
                }
            }
            if !res.removed.is_empty() {
                println!("\nRemoved Files:");
                for p in &res.removed {
                    println!("  - {}", p);
                }
            }
            if !res.modified.is_empty() {
                println!("\nModified Files:");
                for p in &res.modified {
                    println!("  * {}", p);
                }
            }
        }
        Commands::Duplicates { folders } => {
            println!("Scanning folders for duplicates: {:?}", folders);
            let scanner = Scanner::new(scanner_config);
            let paths = scanner.scan_paths(folders);
            let mut file_results: Vec<FileResult> = paths
                .par_iter()
                .map(|p| collect_metadata(p))
                .filter_map(|r| r.ok())
                .collect();

            let duplicate_groups =
                find_duplicates(&mut file_results, hash_algorithm, cache.as_ref())?;

            let mut total_duplicates = 0;
            let mut wasted_space = 0u64;

            for (idx, group) in duplicate_groups.iter().enumerate() {
                println!("\nDuplicate Group #{}", idx + 1);
                let sample_path = &group[0];
                let size = file_results
                    .iter()
                    .find(|fr| fr.path == *sample_path)
                    .map(|fr| fr.size)
                    .unwrap_or(0);

                println!("Files (Size: {} bytes, Status: Identical):", size);
                for file_path in group {
                    println!("  * {}", file_path);
                    total_duplicates += 1;
                }
                wasted_space += size * (group.len() as u64 - 1);
            }

            let stats = ScanStats {
                total_files: file_results.len(),
                total_size: file_results.iter().map(|f| f.size).sum(),
                elapsed: start_time.elapsed(),
                duplicates_count: total_duplicates,
                duplicates_groups: duplicate_groups.len(),
                wasted_space,
                similarity_groups: 0,
                error_count: paths.len() - file_results.len(),
            };
            print_scan_report(&stats);

            handle_exports(&file_results, &cli)?;
        }
        Commands::Similar { folders } => {
            println!(
                "Scanning folders for similarities (Threshold: {:.2}%): {:?}",
                similarity_threshold * 100.0,
                folders
            );
            let scanner = Scanner::new(scanner_config);
            let paths = scanner.scan_paths(folders);
            let mut file_results: Vec<FileResult> = paths
                .par_iter()
                .map(|p| collect_metadata(p))
                .filter_map(|r| r.ok())
                .collect();

            let sim_groups =
                find_similarity_groups(&mut file_results, similarity_mode, similarity_threshold)?;

            for (idx, group) in sim_groups.iter().enumerate() {
                println!("\nSimilarity Group #{}", idx + 1);
                println!(
                    "Files (Average Similarity: {:.2}%):",
                    group.average_similarity * 100.0
                );
                for file_path in &group.files {
                    println!("  * {}", file_path);
                }
            }

            let stats = ScanStats {
                total_files: file_results.len(),
                total_size: file_results.iter().map(|f| f.size).sum(),
                elapsed: start_time.elapsed(),
                duplicates_count: 0,
                duplicates_groups: 0,
                wasted_space: 0,
                similarity_groups: sim_groups.len(),
                error_count: paths.len() - file_results.len(),
            };
            print_scan_report(&stats);

            handle_exports(&file_results, &cli)?;
        }
        Commands::Unique { folders } => {
            println!("Scanning folders for unique files: {:?}", folders);
            let scanner = Scanner::new(scanner_config);
            let paths = scanner.scan_paths(folders);
            let mut file_results: Vec<FileResult> = paths
                .par_iter()
                .map(|p| collect_metadata(p))
                .filter_map(|r| r.ok())
                .collect();

            let _ = find_duplicates(&mut file_results, hash_algorithm, cache.as_ref())?;

            println!("\nUnique Files (no duplicates):");
            let mut unique_count = 0;
            for f in &file_results {
                if f.status != "Duplicate" {
                    println!("  * {} ({})", f.path, f.mime_type);
                    unique_count += 1;
                }
            }
            println!("\nTotal Unique Files: {}", unique_count);
        }
        Commands::Hash { files, algos } => {
            let algos_str = algos.as_deref().unwrap_or(&cli.hash);
            let mut target_algos = Vec::new();
            for part in algos_str.split(',') {
                if let Ok(algo) = part.trim().parse::<HashAlgorithm>() {
                    target_algos.push(algo);
                } else {
                    return Err(DiffScanError::Config(format!(
                        "Unsupported hash algorithm: {}",
                        part
                    )));
                }
            }

            for path in files {
                if !path.exists() {
                    println!("File not found: {:?}", path);
                    continue;
                }
                let computed = hash_file(path, &target_algos)?;
                println!("File: {:?}", path);
                for (algo, value) in computed {
                    println!("  {:<8}: {}", algo.to_str(), value);
                }
            }
        }
        Commands::Report { folders } => {
            let scanner = Scanner::new(scanner_config);
            let paths = scanner.scan_paths(folders);
            let mut file_results: Vec<FileResult> = paths
                .par_iter()
                .map(|p| collect_metadata(p))
                .filter_map(|r| r.ok())
                .collect();

            let duplicate_groups =
                find_duplicates(&mut file_results, hash_algorithm, cache.as_ref())?;
            let mut duplicate_count = 0;
            let mut wasted_space = 0u64;
            for group in &duplicate_groups {
                let sample_path = &group[0];
                let size = file_results
                    .iter()
                    .find(|fr| fr.path == *sample_path)
                    .map(|fr| fr.size)
                    .unwrap_or(0);
                duplicate_count += group.len();
                wasted_space += size * (group.len() as u64 - 1);
            }

            let sim_groups =
                find_similarity_groups(&mut file_results, similarity_mode, similarity_threshold)?;

            let stats = ScanStats {
                total_files: file_results.len(),
                total_size: file_results.iter().map(|f| f.size).sum(),
                elapsed: start_time.elapsed(),
                duplicates_count: duplicate_count,
                duplicates_groups: duplicate_groups.len(),
                wasted_space,
                similarity_groups: sim_groups.len(),
                error_count: paths.len() - file_results.len(),
            };

            print_scan_report(&stats);

            handle_exports(&file_results, &cli)?;
        }
        Commands::Export {
            output,
            format,
            folders,
        } => {
            let scanner = Scanner::new(scanner_config);
            let paths = scanner.scan_paths(folders);
            let file_results: Vec<FileResult> = paths
                .par_iter()
                .map(|p| collect_metadata(p))
                .filter_map(|r| r.ok())
                .collect();

            let filter = ExportFilter {
                duplicates_only: cli.export_duplicates,
                similar_only: cli.export_similar,
                unique_only: cli.export_unique,
                modified_only: false,
                failed_only: false,
                extensions: None,
                min_size: None,
                max_size: None,
            };

            export_results(&file_results, output, format, &filter)?;
            println!(
                "Exported results to {:?} format successfully at {:?}",
                format, output
            );
        }
        Commands::Stats => {
            if let Some(ref db_path) = cache_db_path {
                println!("Cache Database Path: {:?}", db_path);
                if db_path.exists() {
                    let size = std::fs::metadata(db_path)?.len();
                    println!("Database File Size : {:.2} KB", size as f64 / 1024.0);
                } else {
                    println!("Database file has not been created yet.");
                }
            } else {
                println!("SQLite Cache is disabled.");
            }
        }
        Commands::Config { generate } => {
            if *generate {
                let default_toml = r#"[scanner]
recursive = true
hidden = false
system = false
follow_links = false
# min_size = 0
# max_size = 1073741824
# extensions = ["exe", "jpg", "zip"]
# exclude = ["node_modules", ".git"]
# include = []

[hashing]
algorithm = "BLAKE3"
incremental = true

[similarity]
mode = "Fuzzy"
threshold = 0.90

[export]
format = "json"

[performance]
# threads = 4

[cache]
enabled = true
# path = "diffscan_cache.db"

[logging]
level = "info"
"#;
                println!("{}", default_toml);
            } else {
                println!("DiffScan configuration details:\n  TOML config loaded successfully.");
            }
        }
    }

    Ok(())
}

/// Helper function to format and write output files based on CLI parameters (JSON, CSV, HTML, XML, Markdown).
fn handle_exports(files: &[FileResult], cli: &Cli) -> Result<()> {
    let filter = ExportFilter {
        duplicates_only: cli.export_duplicates,
        similar_only: cli.export_similar,
        unique_only: cli.export_unique,
        modified_only: false,
        failed_only: false,
        extensions: None,
        min_size: None,
        max_size: None,
    };

    if let Some(ref out) = cli.json {
        export_results(files, out, "json", &filter)?;
    }
    if let Some(ref out) = cli.csv {
        export_results(files, out, "csv", &filter)?;
    }
    if let Some(ref out) = cli.html {
        export_results(files, out, "html", &filter)?;
    }
    if let Some(ref out) = cli.xml {
        export_results(files, out, "xml", &filter)?;
    }
    if let Some(ref out) = cli.md {
        export_results(files, out, "md", &filter)?;
    }

    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_execute_app_config_generate() {
        let cli = Cli {
            recursive: None,
            hidden: false,
            system: false,
            follow_links: false,
            threads: None,
            min_size: None,
            max_size: None,
            extensions: None,
            exclude: None,
            include: None,
            hash: "BLAKE3".to_string(),
            similarity: 90.0,
            quiet: true,
            verbose: false,
            config: None,
            cache_db: None,
            disable_cache: true,
            json: None,
            csv: None,
            html: None,
            xml: None,
            md: None,
            export_duplicates: false,
            export_similar: false,
            export_unique: false,
            command: Commands::Config { generate: true },
        };
        let res = execute_app(cli);
        assert!(res.is_ok());
    }
}
