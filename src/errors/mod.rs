use std::path::PathBuf;
use thiserror::Error;

/// Unified error type for the DiffScan application and library.
#[derive(Error, Debug)]
pub enum DiffScanError {
    /// An input/output error associated with a specific file path.
    #[error("I/O error at {path:?}: {source}")]
    Io {
        /// The file system path where the error occurred.
        path: PathBuf,
        /// The underlying std::io::Error.
        #[source]
        source: std::io::Error,
    },

    /// A general file system input/output error without a specific path.
    #[error("General I/O error: {0}")]
    GeneralIo(#[from] std::io::Error),

    /// Errors encountered during serialization or deserialization (JSON, CSV, TOML, XML).
    #[error("Serialization error: {0}")]
    Serialization(String),

    /// Errors in parsing or validating configurations.
    #[error("Configuration error: {0}")]
    Config(String),

    /// Database errors from SQLite storage.
    #[error("Database error: {0}")]
    Database(#[from] rusqlite::Error),

    /// Errors that occur during checksum and hash generation.
    #[error("Hash calculation error: {0}")]
    Hash(String),

    /// Errors in the folder structure or file content comparisons.
    #[error("Comparison error: {0}")]
    Comparison(String),

    /// OS-specific errors (hidden/system file queries).
    #[error("Platform-specific error: {0}")]
    Platform(String),

    /// Command-line option parsing or logical CLI check errors.
    #[error("CLI Parsing/Logic error: {0}")]
    Cli(String),
}

pub type Result<T> = std::result::Result<T, DiffScanError>;

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_error_formatting() {
        let err = DiffScanError::Config("Invalid thread count".to_string());
        assert_eq!(err.to_string(), "Configuration error: Invalid thread count");

        let err2 = DiffScanError::Hash("Algo mismatch".to_string());
        assert_eq!(err2.to_string(), "Hash calculation error: Algo mismatch");
    }
}
