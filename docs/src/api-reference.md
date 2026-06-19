# API Reference

DiffScan exposes several high-performance Rust modules for programmatic use.

## Modules

### `duplicates`
Implements Rayon-based parallel duplicate file detection:
- `find_duplicates` finds and clusters duplicate paths across files.

### `comparison`
Folder comparison functions:
- `compare_folders` checks structures, file sizes, and hashes between two folders.

### `scanner`
Directory traversal tools:
- `Scanner` recurses directories and applies user-defined file inclusion/exclusion policies.

### `similarity`
Byte alignment and fuzzy similarity algorithms:
- `compare_files` measures similarity percentage.
- `find_similarity_groups` clusters similar files using LSH and MinHash.

### `hashing`
Streaming hashing implementation:
- `hash_file` computes digests for active algorithms (BLAKE3, SHA-256, MD5, CRC32, etc.) in a single read loop.

### `cache`
SQLite Cache manager:
- `CacheManager` stores and retrieves metadata to avoid duplicate hashing overhead.
