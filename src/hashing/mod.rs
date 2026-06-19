//! High-performance cryptographic and hashing engines for DiffScan.
//!
//! Supports simultaneous generation of multiple hash checksums (BLAKE3, SHA-2, SHA-1, MD5, CRC32)
//! using single-pass streaming with O(1) memory footprint.

use crate::errors::{DiffScanError, Result};
use std::collections::HashMap;
use std::fs::File;
use std::io::{BufReader, Read};
use std::path::Path;

use blake3::Hasher as Blake3Hasher;
use crc32fast::Hasher as Crc32Hasher;
use md5::Context as Md5Context;
use sha1::Sha1;
use sha2::{Digest, Sha224, Sha256, Sha384, Sha512};

/// Supported cryptographic and non-cryptographic checksum algorithms.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, serde::Serialize, serde::Deserialize)]
pub enum HashAlgorithm {
    /// 32-bit Cyclic Redundancy Check.
    Crc32,
    /// Message Digest 5.
    Md5,
    /// Secure Hash Algorithm 1.
    Sha1,
    /// Secure Hash Algorithm 2 (224-bit).
    Sha224,
    /// Secure Hash Algorithm 2 (256-bit).
    Sha256,
    /// Secure Hash Algorithm 2 (384-bit).
    Sha384,
    /// Secure Hash Algorithm 2 (512-bit).
    Sha512,
    /// BLAKE3 cryptographic hash function.
    Blake3,
}

impl std::str::FromStr for HashAlgorithm {
    type Err = ();

    fn from_str(s: &str) -> std::result::Result<Self, Self::Err> {
        match s.to_ascii_uppercase().as_str() {
            "CRC32" => Ok(Self::Crc32),
            "MD5" => Ok(Self::Md5),
            "SHA1" | "SHA-1" => Ok(Self::Sha1),
            "SHA224" | "SHA-224" => Ok(Self::Sha224),
            "SHA256" | "SHA-256" => Ok(Self::Sha256),
            "SHA384" | "SHA-384" => Ok(Self::Sha384),
            "SHA512" | "SHA-512" => Ok(Self::Sha512),
            "BLAKE3" => Ok(Self::Blake3),
            _ => Err(()),
        }
    }
}

impl HashAlgorithm {
    pub fn to_str(&self) -> &'static str {
        match self {
            Self::Crc32 => "CRC32",
            Self::Md5 => "MD5",
            Self::Sha1 => "SHA1",
            Self::Sha224 => "SHA224",
            Self::Sha256 => "SHA256",
            Self::Sha384 => "SHA384",
            Self::Sha512 => "SHA512",
            Self::Blake3 => "BLAKE3",
        }
    }
}

/// Multi-hash pipeline processor to compute multiple digests concurrently over a single stream.
pub struct MultiHasher {
    crc32: Option<Crc32Hasher>,
    md5: Option<Md5Context>,
    sha1: Option<Sha1>,
    sha224: Option<Sha224>,
    sha256: Option<Sha256>,
    sha384: Option<Sha384>,
    sha512: Option<Sha512>,
    blake3: Option<Blake3Hasher>,
}

impl MultiHasher {
    /// Initializes a new MultiHasher instance for the specified set of algorithms.
    pub fn new(algorithms: &[HashAlgorithm]) -> Self {
        Self {
            crc32: if algorithms.contains(&HashAlgorithm::Crc32) {
                Some(Crc32Hasher::new())
            } else {
                None
            },
            md5: if algorithms.contains(&HashAlgorithm::Md5) {
                Some(Md5Context::new())
            } else {
                None
            },
            sha1: if algorithms.contains(&HashAlgorithm::Sha1) {
                Some(Sha1::new())
            } else {
                None
            },
            sha224: if algorithms.contains(&HashAlgorithm::Sha224) {
                Some(Sha224::new())
            } else {
                None
            },
            sha256: if algorithms.contains(&HashAlgorithm::Sha256) {
                Some(Sha256::new())
            } else {
                None
            },
            sha384: if algorithms.contains(&HashAlgorithm::Sha384) {
                Some(Sha384::new())
            } else {
                None
            },
            sha512: if algorithms.contains(&HashAlgorithm::Sha512) {
                Some(Sha512::new())
            } else {
                None
            },
            blake3: if algorithms.contains(&HashAlgorithm::Blake3) {
                Some(Blake3Hasher::new())
            } else {
                None
            },
        }
    }

    /// Updates the digest state of all active algorithms with the given data chunk.
    pub fn update(&mut self, chunk: &[u8]) {
        if let Some(ref mut h) = self.crc32 {
            h.update(chunk);
        }
        if let Some(ref mut h) = self.md5 {
            h.consume(chunk);
        }
        if let Some(ref mut h) = self.sha1 {
            h.update(chunk);
        }
        if let Some(ref mut h) = self.sha224 {
            h.update(chunk);
        }
        if let Some(ref mut h) = self.sha256 {
            h.update(chunk);
        }
        if let Some(ref mut h) = self.sha384 {
            h.update(chunk);
        }
        if let Some(ref mut h) = self.sha512 {
            h.update(chunk);
        }
        if let Some(ref mut h) = self.blake3 {
            h.update(chunk);
        }
    }

    /// Finalizes the calculation and returns a map of algorithm to hex-encoded string digests.
    pub fn finalize(self) -> HashMap<HashAlgorithm, String> {
        let mut results = HashMap::new();
        if let Some(h) = self.crc32 {
            results.insert(HashAlgorithm::Crc32, format!("{:08x}", h.finalize()));
        }
        if let Some(h) = self.md5 {
            results.insert(HashAlgorithm::Md5, to_hex(h.finalize().as_ref()));
        }
        if let Some(h) = self.sha1 {
            results.insert(HashAlgorithm::Sha1, to_hex(h.finalize().as_ref()));
        }
        if let Some(h) = self.sha224 {
            results.insert(HashAlgorithm::Sha224, to_hex(h.finalize().as_ref()));
        }
        if let Some(h) = self.sha256 {
            results.insert(HashAlgorithm::Sha256, to_hex(h.finalize().as_ref()));
        }
        if let Some(h) = self.sha384 {
            results.insert(HashAlgorithm::Sha384, to_hex(h.finalize().as_ref()));
        }
        if let Some(h) = self.sha512 {
            results.insert(HashAlgorithm::Sha512, to_hex(h.finalize().as_ref()));
        }
        if let Some(h) = self.blake3 {
            results.insert(HashAlgorithm::Blake3, h.finalize().to_hex().to_string());
        }
        results
    }
}

/// Helper to convert a byte slice into a lowercase hexadecimal string.
fn to_hex(bytes: &[u8]) -> String {
    let mut s = String::with_capacity(bytes.len() * 2);
    for &b in bytes {
        s.push_str(&format!("{:02x}", b));
    }
    s
}

/// Computes multiple digests for a file in a single streaming pass using a 64KB buffer.
/// Returns a map containing computed hash values for each specified algorithm.
pub fn hash_file(
    path: &Path,
    algorithms: &[HashAlgorithm],
) -> Result<HashMap<HashAlgorithm, String>> {
    let file = File::open(path).map_err(|e| DiffScanError::Io {
        path: path.to_path_buf(),
        source: e,
    })?;
    let mut reader = BufReader::with_capacity(65536, file);
    let mut hasher = MultiHasher::new(algorithms);
    let mut buffer = [0u8; 65536];
    loop {
        let n = reader.read(&mut buffer).map_err(|e| DiffScanError::Io {
            path: path.to_path_buf(),
            source: e,
        })?;
        if n == 0 {
            break;
        }
        hasher.update(&buffer[..n]);
    }
    Ok(hasher.finalize())
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::io::Write;
    use tempfile::NamedTempFile;

    #[test]
    fn test_hash_file_empty() {
        let mut tmp = NamedTempFile::new().unwrap();
        write!(tmp, "").unwrap();
        let path = tmp.path();

        let algos = vec![
            HashAlgorithm::Md5,
            HashAlgorithm::Sha256,
            HashAlgorithm::Blake3,
        ];
        let res = hash_file(path, &algos).unwrap();

        assert_eq!(
            res.get(&HashAlgorithm::Md5).unwrap(),
            "d41d8cd98f00b204e9800998ecf8427e"
        );
        assert_eq!(
            res.get(&HashAlgorithm::Sha256).unwrap(),
            "e3b0c44298fc1c149afbf4c8996fb92427ae41e4649b934ca495991b7852b855"
        );
    }

    #[test]
    fn test_hash_file_content() {
        let mut tmp = NamedTempFile::new().unwrap();
        write!(tmp, "hello world").unwrap();
        let path = tmp.path();

        let algos = vec![HashAlgorithm::Crc32, HashAlgorithm::Md5];
        let res = hash_file(path, &algos).unwrap();

        assert_eq!(
            res.get(&HashAlgorithm::Md5).unwrap(),
            "5eb63bbbe01eeed093cb22bb8f5acdc3"
        );
    }
}
