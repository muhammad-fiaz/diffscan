//! Command-line argument specifications and parser schemas for DiffScan.

use clap::{Parser, Subcommand};
use std::path::PathBuf;

/// Command-line interface parameters for DiffScan.
#[derive(Parser, Debug, Clone)]
#[command(
    name = "diffscan",
    version,
    about = "High-performance cross-platform file analysis utility"
)]
pub struct Cli {
    #[arg(short, long, global = true, help = "Run scanner recursively")]
    pub recursive: Option<bool>,

    #[arg(long, global = true, help = "Scan hidden files & folders")]
    pub hidden: bool,

    #[arg(long, global = true, help = "Scan system files & folders")]
    pub system: bool,

    #[arg(long, global = true, help = "Follow symbolic links")]
    pub follow_links: bool,

    #[arg(
        short,
        long,
        global = true,
        help = "Number of worker threads (default: system count)"
    )]
    pub threads: Option<usize>,

    #[arg(long, global = true, help = "Minimum file size to scan (bytes)")]
    pub min_size: Option<u64>,

    #[arg(long, global = true, help = "Maximum file size to scan (bytes)")]
    pub max_size: Option<u64>,

    #[arg(
        short,
        long,
        global = true,
        value_delimiter = ',',
        help = "Comma-separated list of file extensions (case-insensitive)"
    )]
    pub extensions: Option<Vec<String>>,

    #[arg(
        long,
        global = true,
        value_delimiter = ',',
        help = "Patterns to exclude from paths"
    )]
    pub exclude: Option<Vec<String>>,

    #[arg(
        long,
        global = true,
        value_delimiter = ',',
        help = "Patterns to include from paths"
    )]
    pub include: Option<Vec<String>>,

    #[arg(
        long,
        global = true,
        default_value = "BLAKE3",
        help = "Hash algorithm to use (CRC32, MD5, SHA1, SHA224, SHA256, SHA384, SHA512, BLAKE3)"
    )]
    pub hash: String,

    #[arg(
        long,
        global = true,
        default_value = "90.0",
        help = "Similarity threshold percentage (0.0 to 100.0)"
    )]
    pub similarity: f64,

    #[arg(short, long, global = true, help = "Silence all stdout output")]
    pub quiet: bool,

    #[arg(
        short,
        long,
        global = true,
        help = "Enable verbose diagnostics logging"
    )]
    pub verbose: bool,

    #[arg(long, global = true, help = "Path to diffscan.toml config file")]
    pub config: Option<PathBuf>,

    #[arg(long, global = true, help = "Path to SQLite cache file")]
    pub cache_db: Option<PathBuf>,

    #[arg(long, global = true, help = "Disable database caching")]
    pub disable_cache: bool,

    #[arg(long, global = true, help = "Export to JSON format")]
    pub json: Option<PathBuf>,

    #[arg(long, global = true, help = "Export to CSV format")]
    pub csv: Option<PathBuf>,

    #[arg(long, global = true, help = "Export to HTML format")]
    pub html: Option<PathBuf>,

    #[arg(long, global = true, help = "Export to XML format")]
    pub xml: Option<PathBuf>,

    #[arg(long, global = true, help = "Export to Markdown format")]
    pub md: Option<PathBuf>,

    #[arg(long, global = true, help = "Filter export to duplicates only")]
    pub export_duplicates: bool,

    #[arg(long, global = true, help = "Filter export to similar only")]
    pub export_similar: bool,

    #[arg(long, global = true, help = "Filter export to unique only")]
    pub export_unique: bool,

    #[command(subcommand)]
    pub command: Commands,
}

/// Supported subcommands for DiffScan CLI operations.
#[derive(Subcommand, Debug, Clone)]
pub enum Commands {
    #[command(about = "Compare a list of two or more files directly")]
    Compare {
        #[arg(required = true, num_args = 2.., help = "List of files to compare")]
        files: Vec<PathBuf>,
    },

    #[command(about = "Scan folders and list all files with their details")]
    Scan {
        #[arg(required = true, num_args = 1.., help = "Directories to scan")]
        folders: Vec<PathBuf>,
    },

    #[command(about = "Compare folder contents (Added, Removed, Modified, Unchanged)")]
    Folder {
        #[arg(help = "Source/Old folder")]
        old_dir: PathBuf,
        #[arg(help = "Target/New folder")]
        new_dir: PathBuf,
    },

    #[command(about = "Detect exact duplicates in directories")]
    Duplicates {
        #[arg(required = true, num_args = 1.., help = "Directories to scan for duplicates")]
        folders: Vec<PathBuf>,
    },

    #[command(about = "Detect similar files in directories based on configurable threshold")]
    Similar {
        #[arg(required = true, num_args = 1.., help = "Directories to scan for similarities")]
        folders: Vec<PathBuf>,
    },

    #[command(about = "List unique files (no duplicates) in directories")]
    Unique {
        #[arg(required = true, num_args = 1.., help = "Directories to scan")]
        folders: Vec<PathBuf>,
    },

    #[command(about = "Calculate selected hashes of one or more files")]
    Hash {
        #[arg(required = true, num_args = 1.., help = "Files to hash")]
        files: Vec<PathBuf>,
        #[arg(
            short,
            long,
            help = "List of algorithms to output (comma separated: e.g. md5,sha256,blake3)"
        )]
        algos: Option<String>,
    },

    #[command(about = "Generate a full analysis report of folders")]
    Report {
        #[arg(required = true, num_args = 1.., help = "Directories to analyze")]
        folders: Vec<PathBuf>,
    },

    #[command(about = "Export cached or scanned results to a file")]
    Export {
        #[arg(help = "Destination output file")]
        output: PathBuf,
        #[arg(
            short,
            long,
            default_value = "json",
            help = "Export format (json, csv, html, xml, md)"
        )]
        format: String,
        #[arg(required = true, num_args = 1.., help = "Directories to scan and export")]
        folders: Vec<PathBuf>,
    },

    #[command(about = "Display scanner performance and cache database metrics")]
    Stats,

    #[command(about = "Manage tool configuration")]
    Config {
        #[arg(long, help = "Output default diffscan.toml configuration to terminal")]
        generate: bool,
    },
}

#[cfg(test)]
mod tests {
    use super::*;
    use clap::Parser;

    #[test]
    fn test_cli_parsing_basic() {
        let args = vec!["diffscan", "--recursive", "true", "scan", "."];
        let cli = Cli::try_parse_from(args);
        assert!(cli.is_ok());
        let parsed = cli.unwrap();
        assert_eq!(parsed.recursive, Some(true));
        match parsed.command {
            Commands::Scan { folders } => {
                assert_eq!(folders.len(), 1);
                assert_eq!(folders[0].to_str().unwrap(), ".");
            }
            _ => panic!("Expected Scan command"),
        }
    }
}
