//! Reporting and analytics visualization for DiffScan.
//!
//! Provides formatting helpers to write diagnostic scan summaries, processing throughput speed,
//! duplicate savings estimates, and directory differences directly to stdout.

use crate::comparison::FolderComparisonResult;
use std::time::Duration;

/// Statistics collected during a file scanning and analysis execution.
#[derive(Debug, Clone, Default)]
pub struct ScanStats {
    /// Total count of scanned files.
    pub total_files: usize,
    /// Sum of sizes of all scanned files (in bytes).
    pub total_size: u64,
    /// Time elapsed during execution.
    pub elapsed: Duration,
    /// Total count of exact duplicate files identified.
    pub duplicates_count: usize,
    /// Total count of unique duplicate groups.
    pub duplicates_groups: usize,
    /// Total calculated redundant space in bytes.
    pub wasted_space: u64,
    /// Total count of files matching similarity thresholds.
    pub similarity_groups: usize,
    /// Total count of directory entries that failed to load or scan.
    pub error_count: usize,
}

/// Prints a structured CLI report summarizing scan statistics, duplicates savings, and performance throughput.
pub fn print_scan_report(stats: &ScanStats) {
    let size_mb = stats.total_size as f64 / 1_048_576.0;
    let speed_mb = if stats.elapsed.as_secs_f64() > 0.0 {
        size_mb / stats.elapsed.as_secs_f64()
    } else {
        0.0
    };
    let files_per_sec = if stats.elapsed.as_secs_f64() > 0.0 {
        stats.total_files as f64 / stats.elapsed.as_secs_f64()
    } else {
        0.0
    };

    println!("====================================================");
    println!("                  DIFFSCAN REPORT                  ");
    println!("====================================================");
    println!("Scan Summary:");
    println!("  Total Files Scanned : {}", stats.total_files);
    println!(
        "  Total Data Size     : {:.2} MB ({} bytes)",
        size_mb, stats.total_size
    );
    println!("  Execution Time      : {:?}", stats.elapsed);
    println!();
    println!("Duplicates & Savings Summary:");
    println!("  Duplicate Groups    : {}", stats.duplicates_groups);
    println!("  Duplicate Files     : {}", stats.duplicates_count);
    println!(
        "  Wasted Space        : {:.2} MB ({} bytes)",
        stats.wasted_space as f64 / 1_048_576.0,
        stats.wasted_space
    );
    println!();
    println!("Similarity Summary:");
    println!("  Similarity Groups   : {}", stats.similarity_groups);
    println!();
    println!("Performance Metrics:");
    println!("  Processing Speed    : {:.2} MB/s", speed_mb);
    println!("  Throughput          : {:.2} files/sec", files_per_sec);
    println!();
    if stats.error_count > 0 {
        println!("Error Summary:");
        println!("  Skipped/Failed Files: {}", stats.error_count);
        println!();
    }
    println!("====================================================");
}

/// Prints a structured CLI report showing folders comparison metrics.
pub fn print_folder_comparison_report(res: &FolderComparisonResult, elapsed: Duration) {
    println!("====================================================");
    println!("             FOLDER COMPARISON REPORT               ");
    println!("====================================================");
    println!("Folder Differences:");
    println!("  Added Files     : {}", res.added.len());
    println!("  Removed Files   : {}", res.removed.len());
    println!("  Modified Files  : {}", res.modified.len());
    println!("  Unchanged Files : {}", res.unchanged.len());
    println!();
    println!("Execution Time    : {:?}", elapsed);
    println!("====================================================");
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_print_reports_no_panic() {
        let stats = ScanStats {
            total_files: 10,
            total_size: 1024 * 1024,
            elapsed: Duration::from_millis(500),
            duplicates_count: 2,
            duplicates_groups: 1,
            wasted_space: 512,
            similarity_groups: 0,
            error_count: 0,
        };
        print_scan_report(&stats);

        let cmp = FolderComparisonResult {
            added: vec!["a".to_string()],
            removed: vec![],
            modified: vec![],
            unchanged: vec![],
        };
        print_folder_comparison_report(&cmp, Duration::from_millis(200));
    }
}
