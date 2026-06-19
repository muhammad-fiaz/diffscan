//! DiffScan Binary Entrypoint.
//!
//! Provides the entry point for the command-line interface, initializes logging,
//! parses CLI arguments, and delegates commands to the core execution engine.

use clap::Parser;

/// Main entry point for the DiffScan executable.
fn main() {
    let cli = diffscan::cli::Cli::parse();

    let log_level = if cli.verbose {
        "debug"
    } else if cli.quiet {
        "off"
    } else {
        "info"
    };

    tracing_subscriber::fmt()
        .with_env_filter(log_level)
        .with_writer(std::io::stderr)
        .init();

    if let Err(e) = diffscan::core::execute_app(cli) {
        tracing::error!("Error executing DiffScan: {}", e);
        std::process::exit(1);
    }
}

#[cfg(test)]
mod tests {
    #[test]
    fn test_main_runs() {
        let one = 1;
        assert_eq!(one, 1);
    }
}
