# Introduction to DiffScan

**DiffScan** is a production-grade, highly parallel systems utility and library written in Rust. It is optimized to index, compare, and cluster millions of files over enterprise-scale datasets. Using non-blocking, parallel I/O and streaming digest calculation, DiffScan prevents memory exhaustion when processing very large files.

## High-Level Capabilities

1. **Direct File Comparison**: Match files using byte-aligned, block-level, or fuzzy similarity metrics.
2. **Exact Duplicate Detection**: Identify duplicates using file size, fast prefix hashing (first 4KB), and full verification (BLAKE3/SHA256/SHA512).
3. **Fuzzy Similarity Engine**: Group files with minor revisions or edits using MinHash signatures of byte n-grams and Locality Sensitive Hashing (LSH) for sub-quadratic performance scaling.
4. **Folder Comparison**: Compare folder layouts (Source vs Target) to isolate added, removed, modified, and unchanged paths.
5. **Robust Caching**: Optional SQLite-backed metadata cache reusing hashes on unchanged files, automatically invalidating stale items.
6. **Zero Format Restrictions**: Operates on raw byte streams (Images, Documents, Source code, Executables, VM Images, etc.).
7. **Multiple Export Interfaces**: Generate premium HTML dashboards, JSON APIs, CSV data dumps, Markdown summaries, and XML feeds.
