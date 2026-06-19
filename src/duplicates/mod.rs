//! Duplicate detection module.
//!
//! Provides highly optimized duplicate file detection using a tiered matching strategy:
//! file size -> fast prefix hash -> full cryptographic hash.

use crate::cache::CacheManager;
use crate::errors::Result;
use crate::hashing::{HashAlgorithm, hash_file};
use crate::metadata::FileResult;
use rayon::prelude::*;
use std::collections::HashMap;
use std::path::Path;
use std::sync::{Arc, Mutex};

/// Scans file results to identify groups of exact duplicate files.
///
/// Optimization phase details:
/// 1. Group files by size.
/// 2. For size groups with > 1 file, compute a fast hash of the first 4KB of content.
/// 3. For fast hash groups with > 1 file, compute the full hash to guarantee exact matching.
///
/// Updates each `FileResult` status to "Duplicate" and stores the duplicate group ID.
pub fn find_duplicates(
    files: &mut [FileResult],
    hash_algo: HashAlgorithm,
    cache: Option<&CacheManager>,
) -> Result<Vec<Vec<String>>> {
    let mut size_groups: HashMap<u64, Vec<usize>> = HashMap::new();
    for (idx, f) in files.iter().enumerate() {
        size_groups.entry(f.size).or_default().push(idx);
    }

    let candidates: Vec<Vec<usize>> = size_groups.into_values().filter(|g| g.len() > 1).collect();

    if candidates.is_empty() {
        return Ok(Vec::new());
    }

    let fast_hash_groups = Arc::new(Mutex::new(Vec::new()));

    candidates.into_par_iter().for_each(|group| {
        let mut groups: HashMap<Option<String>, Vec<usize>> = HashMap::new();
        for idx in group {
            let path = Path::new(&files[idx].path);
            let prefix_hash = get_prefix_hash(path).ok();
            groups.entry(prefix_hash).or_default().push(idx);
        }

        let mut guard = fast_hash_groups.lock().unwrap();
        for (_, sub_group) in groups {
            if sub_group.len() > 1 {
                guard.push(sub_group);
            }
        }
    });

    let candidates = Arc::try_unwrap(fast_hash_groups)
        .unwrap()
        .into_inner()
        .unwrap();
    if candidates.is_empty() {
        return Ok(Vec::new());
    }

    let full_hash_map: Arc<Mutex<HashMap<String, Vec<usize>>>> =
        Arc::new(Mutex::new(HashMap::new()));

    candidates.into_par_iter().for_each(|group| {
        for idx in group {
            let path_str = files[idx].path.clone();
            let path = Path::new(&path_str);
            let size = files[idx].size;
            let mtime = std::fs::metadata(path).and_then(|m| m.modified()).ok();

            let mut cached_hashes = None;
            if let Some(c) = cache
                && let Some(t) = mtime
                && let Ok(Some(cached)) = c.get_cached_hashes(path, size, t)
            {
                cached_hashes = Some(cached);
            }

            let hashes = if let Some(mut cached) = cached_hashes {
                if cached.contains_key(hash_algo.to_str()) {
                    cached
                } else {
                    if let Ok(new_hashes) = hash_file(path, &[hash_algo]) {
                        for (algo, val) in new_hashes {
                            cached.insert(algo.to_str().to_string(), val);
                        }
                        if let Some(c) = cache
                            && let Some(t) = mtime
                        {
                            let _ = c.store_hashes(path, size, t, &cached);
                        }
                    }
                    cached
                }
            } else {
                let mut map = HashMap::new();
                if let Ok(new_hashes) = hash_file(path, &[hash_algo]) {
                    for (algo, val) in new_hashes {
                        map.insert(algo.to_str().to_string(), val);
                    }
                    if let Some(c) = cache
                        && let Some(t) = mtime
                    {
                        let _ = c.store_hashes(path, size, t, &map);
                    }
                }
                map
            };

            if let Some(hash_val) = hashes.get(hash_algo.to_str()) {
                let mut guard = full_hash_map.lock().unwrap();
                guard.entry(hash_val.clone()).or_default().push(idx);
            }
        }
    });

    let hash_groups = Arc::try_unwrap(full_hash_map)
        .unwrap()
        .into_inner()
        .unwrap();

    let mut duplicate_groups = Vec::new();
    let mut group_counter = 0;

    for (hash_val, group) in hash_groups {
        if group.len() > 1 {
            group_counter += 1;
            let group_id = format!("Group #{}", group_counter);
            let mut paths = Vec::new();
            for idx in group {
                files[idx].status = "Duplicate".to_string();
                files[idx].duplicate_group = Some(group_id.clone());
                files[idx]
                    .hashes
                    .insert(hash_algo.to_str().to_string(), hash_val.clone());
                paths.push(files[idx].path.clone());
            }
            duplicate_groups.push(paths);
        }
    }

    Ok(duplicate_groups)
}

/// Computes a fast BLAKE3 prefix hash over the first 4KB of a file to check for preliminary matching.
fn get_prefix_hash(path: &Path) -> std::io::Result<String> {
    use std::fs::File;
    use std::io::Read;

    let mut file = File::open(path)?;
    let mut buffer = [0u8; 4096];
    let n = file.read(&mut buffer)?;

    let hash = blake3::hash(&buffer[..n]);
    Ok(hash.to_hex().to_string())
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::config::ScannerConfig;
    use crate::metadata::collect_metadata;
    use crate::scanner::Scanner;
    use std::fs;

    #[test]
    fn test_scanner_and_duplicate_detection() {
        let tmp = tempfile::Builder::new()
            .prefix("diffscan_test")
            .tempdir()
            .unwrap();
        let root = tmp.path();

        // Create 3 identical files
        let path_a = root.join("file_a.txt");
        let path_b = root.join("file_b.txt");
        let path_c = root.join("file_c.txt");
        let path_d = root.join("unique.txt"); // unique file

        fs::write(&path_a, "identical content").unwrap();
        fs::write(&path_b, "identical content").unwrap();
        fs::write(&path_c, "identical content").unwrap();
        fs::write(&path_d, "other content").unwrap();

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
        let paths = scanner.scan_paths(&[root.to_path_buf()]);

        assert_eq!(paths.len(), 4);

        let mut file_results: Vec<FileResult> =
            paths.iter().map(|p| collect_metadata(p).unwrap()).collect();

        // Find duplicates (using BLAKE3)
        let duplicates = find_duplicates(&mut file_results, HashAlgorithm::Blake3, None).unwrap();

        // Should find 1 duplicate group with 3 files
        assert_eq!(duplicates.len(), 1);
        assert_eq!(duplicates[0].len(), 3);
        assert!(duplicates[0].contains(&path_a.to_string_lossy().to_string()));
        assert!(duplicates[0].contains(&path_b.to_string_lossy().to_string()));
        assert!(duplicates[0].contains(&path_c.to_string_lossy().to_string()));
    }
}
