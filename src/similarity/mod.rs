//! File similarity calculation and clustering engine for DiffScan.
//!
//! Implements five comparative modes:
//! - Exact: Cryptographic hash match.
//! - Binary: Byte alignment overlap.
//! - Chunk: Block Jaccard matching.
//! - Hash: Segmented hash vector alignment.
//! - Fuzzy: Sliding-window MinHash shingles (Locality Sensitive Hashing).

use crate::errors::{DiffScanError, Result};
use crate::metadata::FileResult;
use rayon::prelude::*;
use std::collections::{HashMap, HashSet};
use std::path::Path;
use std::sync::{Arc, Mutex};

/// Supported similarity calculation modes for file comparison.
#[derive(Debug, Clone, Copy, PartialEq, Eq, serde::Serialize, serde::Deserialize)]
pub enum SimilarityMode {
    /// Identical content matching (returns 1.0 or 0.0).
    Exact,
    /// Direct byte alignment comparison.
    Binary,
    /// Block-based set overlap comparison.
    Chunk,
    /// Segmented hash matches.
    Hash,
    /// Sliding window shingle MinHash.
    Fuzzy,
}

impl SimilarityMode {
    /// Converts similarity mode to string representation.
    pub fn to_str(&self) -> &'static str {
        match self {
            Self::Exact => "Exact",
            Self::Binary => "Binary",
            Self::Chunk => "Chunk",
            Self::Hash => "Hash",
            Self::Fuzzy => "Fuzzy",
        }
    }
}

impl std::str::FromStr for SimilarityMode {
    type Err = ();

    fn from_str(s: &str) -> std::result::Result<Self, Self::Err> {
        match s.to_ascii_uppercase().as_str() {
            "EXACT" => Ok(Self::Exact),
            "BINARY" => Ok(Self::Binary),
            "CHUNK" => Ok(Self::Chunk),
            "HASH" => Ok(Self::Hash),
            "FUZZY" => Ok(Self::Fuzzy),
            _ => Err(()),
        }
    }
}

/// Compares two files based on the specified similarity calculation mode.
/// Returns a similarity score ratio from 0.0 (entirely different) to 1.0 (identical).
pub fn compare_files(path1: &Path, path2: &Path, mode: SimilarityMode) -> Result<f64> {
    match mode {
        SimilarityMode::Exact => compare_exact(path1, path2),
        SimilarityMode::Binary => compare_binary(path1, path2),
        SimilarityMode::Chunk => compare_chunk(path1, path2),
        SimilarityMode::Hash => compare_hash(path1, path2),
        SimilarityMode::Fuzzy => compare_fuzzy(path1, path2),
    }
}

/// Performs an exact content comparison using BLAKE3.
/// Returns 1.0 if hashes are identical, 0.0 otherwise.
fn compare_exact(path1: &Path, path2: &Path) -> Result<f64> {
    let size1 = std::fs::metadata(path1).map(|m| m.len()).unwrap_or(0);
    let size2 = std::fs::metadata(path2).map(|m| m.len()).unwrap_or(0);
    if size1 != size2 {
        return Ok(0.0);
    }
    let h1 = crate::hashing::hash_file(path1, &[crate::hashing::HashAlgorithm::Blake3])?;
    let h2 = crate::hashing::hash_file(path2, &[crate::hashing::HashAlgorithm::Blake3])?;
    if h1.get(&crate::hashing::HashAlgorithm::Blake3)
        == h2.get(&crate::hashing::HashAlgorithm::Blake3)
    {
        Ok(1.0)
    } else {
        Ok(0.0)
    }
}

/// Performs a byte-by-byte direct alignment/overlap comparison.
fn compare_binary(path1: &Path, path2: &Path) -> Result<f64> {
    use std::fs::File;
    use std::io::Read;
    let mut f1 = File::open(path1).map_err(|e| DiffScanError::Io {
        path: path1.to_path_buf(),
        source: e,
    })?;
    let mut f2 = File::open(path2).map_err(|e| DiffScanError::Io {
        path: path2.to_path_buf(),
        source: e,
    })?;

    let size1 = f1.metadata().map(|m| m.len()).unwrap_or(0);
    let size2 = f2.metadata().map(|m| m.len()).unwrap_or(0);
    let max_size = std::cmp::max(size1, size2);
    if max_size == 0 {
        return Ok(1.0);
    }

    let mut buf1 = [0u8; 8192];
    let mut buf2 = [0u8; 8192];
    let mut matching_bytes = 0u64;

    loop {
        let n1 = f1.read(&mut buf1).unwrap_or(0);
        let n2 = f2.read(&mut buf2).unwrap_or(0);
        if n1 == 0 && n2 == 0 {
            break;
        }
        let limit = std::cmp::min(n1, n2);
        for i in 0..limit {
            if buf1[i] == buf2[i] {
                matching_bytes += 1;
            }
        }
    }

    Ok(matching_bytes as f64 / max_size as f64)
}

/// Divides files into 1KB blocks and calculates Jaccard similarity of block hash sets.
fn compare_chunk(path1: &Path, path2: &Path) -> Result<f64> {
    use std::fs::File;
    use std::io::Read;

    let mut f1 = File::open(path1).map_err(|e| DiffScanError::Io {
        path: path1.to_path_buf(),
        source: e,
    })?;
    let mut f2 = File::open(path2).map_err(|e| DiffScanError::Io {
        path: path2.to_path_buf(),
        source: e,
    })?;

    let mut set1 = HashSet::new();
    let mut set2 = HashSet::new();
    let mut buf = [0u8; 1024];

    while let Ok(n) = f1.read(&mut buf) {
        if n == 0 {
            break;
        }
        let h = blake3::hash(&buf[..n]);
        set1.insert(h);
    }
    while let Ok(n) = f2.read(&mut buf) {
        if n == 0 {
            break;
        }
        let h = blake3::hash(&buf[..n]);
        set2.insert(h);
    }

    if set1.is_empty() && set2.is_empty() {
        return Ok(1.0);
    }

    let intersection = set1.intersection(&set2).count();
    let union = set1.union(&set2).count();

    Ok(intersection as f64 / union as f64)
}

/// Compares lists of intermediate hashes over 32 segments.
fn compare_hash(path1: &Path, path2: &Path) -> Result<f64> {
    let hashes1 = get_segment_hashes(path1)?;
    let hashes2 = get_segment_hashes(path2)?;

    let mut match_count = 0;
    for (h1, h2) in hashes1.iter().zip(hashes2.iter()) {
        if h1 == h2 {
            match_count += 1;
        }
    }
    Ok(match_count as f64 / 32.0)
}

/// Computes a list of BLAKE3 hashes for 32 segmented file blocks.
fn get_segment_hashes(path: &Path) -> Result<Vec<blake3::Hash>> {
    use std::fs::File;
    use std::io::{Read, Seek, SeekFrom};
    let mut file = File::open(path).map_err(|e| DiffScanError::Io {
        path: path.to_path_buf(),
        source: e,
    })?;
    let size = file.metadata().map(|m| m.len()).unwrap_or(0);
    if size == 0 {
        return Ok(vec![blake3::hash(&[]); 32]);
    }

    let seg_size = (size as f64 / 32.0).ceil() as u64;
    let mut hashes = Vec::with_capacity(32);
    let mut chunk_buf = [0u8; 65536];

    for i in 0..32 {
        let pos = i * seg_size;
        if pos >= size {
            hashes.push(blake3::hash(&[]));
            continue;
        }
        file.seek(SeekFrom::Start(pos))
            .map_err(|e| DiffScanError::Io {
                path: path.to_path_buf(),
                source: e,
            })?;

        let mut remaining = std::cmp::min(seg_size, size - pos);
        let mut hasher = blake3::Hasher::new();
        while remaining > 0 {
            let to_read = std::cmp::min(remaining, chunk_buf.len() as u64) as usize;
            let n = file
                .read(&mut chunk_buf[..to_read])
                .map_err(|e| DiffScanError::Io {
                    path: path.to_path_buf(),
                    source: e,
                })?;
            if n == 0 {
                break;
            }
            hasher.update(&chunk_buf[..n]);
            remaining -= n as u64;
        }
        hashes.push(hasher.finalize());
    }

    Ok(hashes)
}

/// Computes rolling MinHash signatures of byte n-grams to estimate similarity.
fn compare_fuzzy(path1: &Path, path2: &Path) -> Result<f64> {
    let sig1 = get_minhash_signature(path1)?;
    let sig2 = get_minhash_signature(path2)?;

    let mut match_count = 0;
    for i in 0..128 {
        if sig1[i] == sig2[i] {
            match_count += 1;
        }
    }
    Ok(match_count as f64 / 128.0)
}

/// Computes the MinHash signature of a file's content shingle sets.
fn get_minhash_signature(path: &Path) -> Result<Vec<u64>> {
    use std::fs::File;
    use std::io::Read;

    let mut file = File::open(path).map_err(|e| DiffScanError::Io {
        path: path.to_path_buf(),
        source: e,
    })?;
    let mut sig = vec![u64::MAX; 128];
    let mut buffer = vec![0u8; 65536];
    let mut window = Vec::with_capacity(8);

    while let Ok(n) = file.read(&mut buffer) {
        if n == 0 {
            break;
        }
        for &byte in &buffer[..n] {
            if window.len() >= 8 {
                window.remove(0);
            }
            window.push(byte);
            if window.len() == 8 {
                let base_hash = hash_window(&window);
                for (i, slot) in sig.iter_mut().enumerate() {
                    let salt = i as u64;
                    let mixed = base_hash
                        .wrapping_add(salt)
                        .wrapping_mul(0x517cc1b727220a95);
                    if mixed < *slot {
                        *slot = mixed;
                    }
                }
            }
        }
    }

    Ok(sig)
}

/// Simple FNV hash implementation for a rolling window of 8 bytes.
fn hash_window(window: &[u8]) -> u64 {
    let mut hash = 0xcbf29ce484222325u64;
    for &b in window {
        hash ^= b as u64;
        hash = hash.wrapping_mul(0x100000001b3u64);
    }
    hash
}

/// Represents a group of files sharing a high similarity score.
pub struct SimilarityGroup {
    /// List of paths belonging to this group.
    pub files: Vec<String>,
    /// Average similarity ratio of files in this group.
    pub average_similarity: f64,
}

/// Groups multiple files together using Locality Sensitive Hashing (LSH) and MinHash signatures.
pub fn find_similarity_groups(
    files: &mut [FileResult],
    mode: SimilarityMode,
    threshold: f64,
) -> Result<Vec<SimilarityGroup>> {
    if files.len() < 2 {
        return Ok(Vec::new());
    }

    // 1. Compute MinHash signatures for all files
    let signatures: Vec<(usize, Vec<u64>)> = files
        .par_iter()
        .enumerate()
        .map(|(idx, f)| {
            let path = Path::new(&f.path);
            let sig = get_minhash_signature(path).unwrap_or_else(|_| vec![u64::MAX; 128]);
            (idx, sig)
        })
        .collect();

    // 2. LSH Bucketing: Partition 128-byte signature into 8 bands of 16 values
    let num_bands = 8;
    let rows_per_band = 16;
    let mut buckets: HashMap<(usize, u64), Vec<usize>> = HashMap::new();

    for (idx, sig) in &signatures {
        for band in 0..num_bands {
            let start = band * rows_per_band;
            let end = start + rows_per_band;
            let slice = &sig[start..end];

            // FNV hash of the band slice
            let mut hasher = 0xcbf29ce484222325u64;
            for &val in slice {
                hasher ^= val;
                hasher = hasher.wrapping_mul(0x100000001b3u64);
            }
            buckets.entry((band, hasher)).or_default().push(*idx);
        }
    }

    // 3. Find candidate pairs (files sharing at least one bucket)
    let mut candidate_pairs = HashSet::new();
    for (_, indices) in buckets {
        if indices.len() > 1 {
            for i in 0..indices.len() {
                for j in (i + 1)..indices.len() {
                    let u = indices[i];
                    let v = indices[j];
                    let min_idx = std::cmp::min(u, v);
                    let max_idx = std::cmp::max(u, v);
                    candidate_pairs.insert((min_idx, max_idx));
                }
            }
        }
    }

    // 4. Calculate actual similarity score for candidate pairs
    let scored_pairs = Arc::new(Mutex::new(Vec::new()));
    candidate_pairs.into_par_iter().for_each(|(u, v)| {
        let p1 = Path::new(&files[u].path);
        let p2 = Path::new(&files[v].path);
        if let Ok(score) = compare_files(p1, p2, mode)
            && score >= threshold
        {
            scored_pairs.lock().unwrap().push((u, v, score));
        }
    });

    let pairs = Arc::try_unwrap(scored_pairs).unwrap().into_inner().unwrap();

    // 5. Connect pairs into components (disjoint set or simple grouping)
    let mut parent: Vec<usize> = (0..files.len()).collect();
    fn find(i: usize, parent: &mut [usize]) -> usize {
        let mut root = i;
        while parent[root] != root {
            root = parent[root];
        }
        let mut curr = i;
        while curr != root {
            let next = parent[curr];
            parent[curr] = root;
            curr = next;
        }
        root
    }

    fn union(i: usize, j: usize, parent: &mut [usize]) {
        let root_i = find(i, parent);
        let root_j = find(j, parent);
        if root_i != root_j {
            parent[root_i] = root_j;
        }
    }

    let mut pair_scores = HashMap::new();
    for &(u, v, score) in &pairs {
        union(u, v, &mut parent);
        pair_scores.insert((std::cmp::min(u, v), std::cmp::max(u, v)), score);
    }

    // Group index by root
    let mut groups_map: HashMap<usize, Vec<usize>> = HashMap::new();
    for i in 0..files.len() {
        let root = find(i, &mut parent);
        groups_map.entry(root).or_default().push(i);
    }

    let mut result_groups = Vec::new();
    let mut group_counter = 0;

    for (_root, members) in groups_map {
        // A group needs at least 2 members
        if members.len() > 1 {
            group_counter += 1;
            let group_id = format!("Similarity Group #{}", group_counter);

            let mut paths = Vec::new();
            let mut sum_scores = 0.0;
            let mut comparison_count = 0;

            for i in 0..members.len() {
                let u = members[i];
                paths.push(files[u].path.clone());
                files[u].status = "Similar".to_string();

                for &v in members.iter().skip(i + 1) {
                    let key = (std::cmp::min(u, v), std::cmp::max(u, v));
                    if let Some(&score) = pair_scores.get(&key) {
                        sum_scores += score;
                        comparison_count += 1;
                    }
                }
            }

            let avg_score = if comparison_count > 0 {
                sum_scores / comparison_count as f64
            } else {
                threshold
            };

            for &u in &members {
                files[u].similarity_score = Some(avg_score);
                files[u].duplicate_group = Some(group_id.clone());
            }

            result_groups.push(SimilarityGroup {
                files: paths,
                average_similarity: avg_score,
            });
        }
    }

    Ok(result_groups)
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::fs;
    use tempfile::tempdir;

    #[test]
    fn test_similarity_modes() {
        let tmp = tempdir().unwrap();
        let root = tmp.path();

        let path_a = root.join("report.txt");
        let path_b = root.join("report_edited.txt");

        // Two files that are highly similar but slightly edited
        fs::write(
            &path_a,
            "This is the original annual business report of the corporation for the year 2026.",
        )
        .unwrap();
        fs::write(&path_b, "This is the original annual business report of the corporation for the year 2026. Edited: we made some profits.").unwrap();

        // Exact should be 0.0
        let score_exact = compare_files(&path_a, &path_b, SimilarityMode::Exact).unwrap();
        assert_eq!(score_exact, 0.0);

        // Fuzzy (MinHash) similarity should be high (greater than 0.5)
        let score_fuzzy = compare_files(&path_a, &path_b, SimilarityMode::Fuzzy).unwrap();
        assert!(
            score_fuzzy > 0.5,
            "Expected fuzzy score to be high, got {}",
            score_fuzzy
        );
    }
}
