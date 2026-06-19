//! SQLite-backed database cache manager for DiffScan.
//!
//! Stores calculated cryptographic file hashes to avoid redundant I/O during re-scans.
//! Automatically invalidates entries when file size or modification time changes.

use crate::errors::{DiffScanError, Result};
use rusqlite::{Connection, params};
use std::collections::HashMap;
use std::path::Path;
use std::sync::Mutex;

/// Thread-safe database cache manager backed by SQLite.
/// Stores file path, metadata parameters, and precomputed checksum maps to prevent redundant work.
pub struct CacheManager {
    conn: Mutex<Connection>,
}

impl CacheManager {
    /// Opens an SQLite database connection at the specified path, creating the database file
    /// and `file_cache` table if they do not already exist.
    pub fn open_or_create(db_path: &Path) -> Result<Self> {
        if let Some(parent) = db_path.parent() {
            std::fs::create_dir_all(parent).map_err(|e| DiffScanError::Io {
                path: parent.to_path_buf(),
                source: e,
            })?;
        }

        let conn = Connection::open(db_path)?;
        conn.execute(
            "CREATE TABLE IF NOT EXISTS file_cache (
                path TEXT PRIMARY KEY,
                size INTEGER NOT NULL,
                modified_time_secs INTEGER NOT NULL,
                modified_time_nanos INTEGER NOT NULL,
                hashes_json TEXT NOT NULL
            );",
            [],
        )?;
        Ok(Self {
            conn: Mutex::new(conn),
        })
    }

    /// Creates an in-memory SQLite database cache for testing or temporary execution sessions.
    pub fn open_temp() -> Result<Self> {
        let conn = Connection::open_in_memory()?;
        conn.execute(
            "CREATE TABLE IF NOT EXISTS file_cache (
                path TEXT PRIMARY KEY,
                size INTEGER NOT NULL,
                modified_time_secs INTEGER NOT NULL,
                modified_time_nanos INTEGER NOT NULL,
                hashes_json TEXT NOT NULL
            );",
            [],
        )?;
        Ok(Self {
            conn: Mutex::new(conn),
        })
    }

    /// Retrieves the cached checksum map for a file if its size and modification timestamp match.
    pub fn get_cached_hashes(
        &self,
        path: &Path,
        size: u64,
        modified_time: std::time::SystemTime,
    ) -> Result<Option<HashMap<String, String>>> {
        let path_str = path.to_string_lossy().to_string();
        let (sec, nano) = match modified_time.duration_since(std::time::UNIX_EPOCH) {
            Ok(d) => (d.as_secs() as i64, d.subsec_nanos() as i32),
            Err(_) => (0, 0),
        };

        let conn = self.conn.lock().unwrap();
        let mut stmt = conn.prepare(
            "SELECT hashes_json FROM file_cache 
             WHERE path = ?1 AND size = ?2 AND modified_time_secs = ?3 AND modified_time_nanos = ?4"
        )?;

        let mut rows = stmt.query(params![path_str, size as i64, sec, nano])?;
        if let Some(row) = rows.next()? {
            let json_str: String = row.get(0)?;
            let hashes: HashMap<String, String> = serde_json::from_str(&json_str)
                .map_err(|e| DiffScanError::Serialization(e.to_string()))?;
            Ok(Some(hashes))
        } else {
            Ok(None)
        }
    }

    /// Saves the checksum map for a file in the SQLite cache, indexed by file size and modification time.
    pub fn store_hashes(
        &self,
        path: &Path,
        size: u64,
        modified_time: std::time::SystemTime,
        hashes: &HashMap<String, String>,
    ) -> Result<()> {
        let path_str = path.to_string_lossy().to_string();
        let (sec, nano) = match modified_time.duration_since(std::time::UNIX_EPOCH) {
            Ok(d) => (d.as_secs() as i64, d.subsec_nanos() as i32),
            Err(_) => (0, 0),
        };
        let hashes_json = serde_json::to_string(hashes)
            .map_err(|e| DiffScanError::Serialization(e.to_string()))?;

        let conn = self.conn.lock().unwrap();
        conn.execute(
            "INSERT OR REPLACE INTO file_cache (path, size, modified_time_secs, modified_time_nanos, hashes_json)
             VALUES (?1, ?2, ?3, ?4, ?5)",
            params![path_str, size as i64, sec, nano, hashes_json],
        )?;
        Ok(())
    }

    /// Deletes cache entries for files that no longer exist on the filesystem.
    /// Returns the number of cleaned records.
    pub fn clean_stale_entries(&self) -> Result<usize> {
        let conn = self.conn.lock().unwrap();
        let mut stmt = conn.prepare("SELECT path FROM file_cache")?;
        let rows = stmt.query_map([], |row| {
            let p: String = row.get(0)?;
            Ok(p)
        })?;

        let mut stale_paths = Vec::new();
        for path_res in rows {
            let path_str = path_res?;
            let path = Path::new(&path_str);
            if !path.exists() {
                stale_paths.push(path_str);
            }
        }

        let count = stale_paths.len();
        if count > 0 {
            let mut del_stmt = conn.prepare("DELETE FROM file_cache WHERE path = ?1")?;
            for p in stale_paths {
                del_stmt.execute(params![p])?;
            }
        }

        Ok(count)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::time::SystemTime;

    #[test]
    fn test_cache_manager_in_memory() {
        let cache = CacheManager::open_temp().unwrap();
        let path = Path::new("dummy_file.txt");
        let mtime = SystemTime::now();

        // 1. Get cached should return None
        let cached = cache.get_cached_hashes(path, 1234, mtime).unwrap();
        assert!(cached.is_none());

        // 2. Store some hashes
        let mut hashes = HashMap::new();
        hashes.insert("BLAKE3".to_string(), "abc123hash".to_string());
        cache.store_hashes(path, 1234, mtime, &hashes).unwrap();

        // 3. Get cached should return the stored hash
        let cached = cache.get_cached_hashes(path, 1234, mtime).unwrap().unwrap();
        assert_eq!(cached.get("BLAKE3").unwrap(), "abc123hash");

        // 4. Stale cleanup
        let cleaned = cache.clean_stale_entries().unwrap();
        assert_eq!(cleaned, 1); // dummy_file.txt does not exist, so it should be cleaned
    }
}
