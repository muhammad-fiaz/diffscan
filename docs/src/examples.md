# Library Examples

DiffScan provides several standard runnable examples in the `examples/` folder. You can execute these using:

```bash
cargo run --example <example_name>
```

Here is the source code for each example.

## Basic API Usage (`api_usage`)

Demonstrates recursively scanning directory path lists, collecting file metadata, and detecting duplicate groups.

```rust
{{#include ../../examples/api_usage.rs}}
```

## Folder Comparison (`folder_comparison`)

Demonstrates programmatic folder-to-folder structure diffing.

```rust
{{#include ../../examples/folder_comparison.rs}}
```

## Fuzzy Similarity Clustering (`fuzzy_similarity`)

Demonstrates sliding-window MinHash clustering with Locality Sensitive Hashing (LSH) to group similar documents.

```rust
{{#include ../../examples/fuzzy_similarity.rs}}
```
