# Configuration

You can customize the defaults of DiffScan by placing a `diffscan.toml` configuration file in your working directory.

## Sample Configuration File

```toml
[scanner]
# Walk directories recursively
recursive = true

# Include hidden files & folders
hidden = false

# Include system files & folders
system = false

# Follow symbolic links
follow_links = false

# Minimum file size to scan (bytes)
# min_size = 1024

# Maximum file size to scan (bytes)
# max_size = 1073741824

[hashing]
# Default hashing algorithm (BLAKE3, SHA256, SHA512, MD5, etc.)
algorithm = "BLAKE3"

# Read files incrementally to prevent memory bloat
incremental = true

[similarity]
# Similarity mode (Exact, Binary, Chunk, Hash, Fuzzy)
mode = "Fuzzy"

# Similarity threshold (0.0 to 1.0)
threshold = 0.90

[cache]
# Use SQLite database to cache file metadata and computed hashes
enabled = true
# path = "diffscan_cache.db"
```
