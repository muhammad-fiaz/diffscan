//! Command-line argument parsing and routing module for DiffScan.
//!
//! Exposes the primary CLI interface structures and subcommands powered by `clap`.

pub mod args;

pub use args::{Cli, Commands};

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_exports() {
        let _mode = Commands::Stats;
    }
}
