use std::collections::HashMap;
use std::path::{Path, PathBuf};
use std::time::SystemTime;

use serde::{Deserialize, Serialize};

use crate::error::AppResult;

/// Default cache size limit: 2 GB.
const DEFAULT_MAX_CACHE_BYTES: u64 = 2 * 1024 * 1024 * 1024;

/// Metadata for a single cached file.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct CacheEntry {
    pub local_path: PathBuf,
    pub remote_path: String,
    pub connection_id: String,
    pub size: u64,
    /// Remote modification time (Unix timestamp seconds).
    pub remote_mtime: u64,
    /// Remote file size for conflict detection.
    pub remote_size: u64,
    /// BLAKE3 hash of the cached content.
    pub content_hash: String,
    /// Last access timestamp (Unix millis) for LRU eviction.
    pub last_accessed: u64,
}

/// LRU file cache for remote files.
pub struct RemoteCache {
    cache_dir: PathBuf,
    entries: HashMap<String, CacheEntry>, // keyed by "connection_id:remote_path"
    max_size_bytes: u64,
    current_size_bytes: u64,
}

impl RemoteCache {
    /// Create a new cache in the given directory.
    pub fn new(cache_dir: PathBuf) -> Self {
        std::fs::create_dir_all(&cache_dir).ok();
        Self {
            cache_dir,
            entries: HashMap::new(),
            max_size_bytes: DEFAULT_MAX_CACHE_BYTES,
            current_size_bytes: 0,
        }
    }

    /// Build the cache key from connection id and remote path.
    fn cache_key(connection_id: &str, remote_path: &str) -> String {
        format!("{connection_id}:{remote_path}")
    }

    /// Get the local cache path for a remote file.
    /// The path is derived from a hash of the connection_id + remote_path.
    fn local_path_for(&self, connection_id: &str, remote_path: &str) -> PathBuf {
        let hash = blake3::hash(format!("{connection_id}:{remote_path}").as_bytes());
        let hex = hash.to_hex();
        // Preserve the original extension for editor language detection.
        let ext = Path::new(remote_path)
            .extension()
            .and_then(|e| e.to_str())
            .unwrap_or("dat");
        self.cache_dir.join(format!("{hex}.{ext}"))
    }

    /// Look up a cached entry. Returns `None` if not cached or if the remote
    /// file has changed (mtime/size mismatch).
    #[allow(dead_code)]
    pub fn get(
        &mut self,
        connection_id: &str,
        remote_path: &str,
        remote_mtime: u64,
        remote_size: u64,
    ) -> Option<&CacheEntry> {
        let key = Self::cache_key(connection_id, remote_path);
        let entry = self.entries.get_mut(&key)?;

        // Conflict detection: if remote mtime or size changed, invalidate.
        if entry.remote_mtime != remote_mtime || entry.remote_size != remote_size {
            tracing::info!(
                "Cache invalidated for {remote_path}: mtime {}/{}, size {}/{}",
                entry.remote_mtime,
                remote_mtime,
                entry.remote_size,
                remote_size,
            );
            return None;
        }

        // Check that the local file still exists.
        if !entry.local_path.exists() {
            return None;
        }

        // Update LRU timestamp.
        entry.last_accessed = now_millis();

        Some(entry)
    }

    /// Store file data in the cache, evicting old entries if necessary.
    pub fn put(
        &mut self,
        connection_id: &str,
        remote_path: &str,
        data: &[u8],
        remote_mtime: u64,
        remote_size: u64,
    ) -> AppResult<PathBuf> {
        let size = data.len() as u64;

        // Evict until there is room.
        self.evict_until_room(size);

        let local_path = self.local_path_for(connection_id, remote_path);

        // Write to disk.
        if let Some(parent) = local_path.parent() {
            std::fs::create_dir_all(parent)?;
        }
        std::fs::write(&local_path, data)?;

        let content_hash = blake3::hash(data).to_hex().to_string();
        let key = Self::cache_key(connection_id, remote_path);

        // Remove old entry for this key if it exists.
        if let Some(old) = self.entries.remove(&key) {
            self.current_size_bytes = self.current_size_bytes.saturating_sub(old.size);
        }

        self.entries.insert(
            key,
            CacheEntry {
                local_path: local_path.clone(),
                remote_path: remote_path.to_string(),
                connection_id: connection_id.to_string(),
                size,
                remote_mtime,
                remote_size,
                content_hash,
                last_accessed: now_millis(),
            },
        );
        self.current_size_bytes += size;

        Ok(local_path)
    }

    /// Get the local cache path for a previously cached file (without validation).
    #[allow(dead_code)]
    pub fn cached_path(&self, connection_id: &str, remote_path: &str) -> Option<PathBuf> {
        let key = Self::cache_key(connection_id, remote_path);
        self.entries.get(&key).map(|e| e.local_path.clone())
    }

    /// Evict least-recently-used entries until `needed` bytes are available.
    fn evict_until_room(&mut self, needed: u64) {
        while self.current_size_bytes + needed > self.max_size_bytes && !self.entries.is_empty() {
            // Find least recently accessed entry.
            let lru_key = self
                .entries
                .iter()
                .min_by_key(|(_, e)| e.last_accessed)
                .map(|(k, _)| k.clone());

            if let Some(key) = lru_key {
                if let Some(entry) = self.entries.remove(&key) {
                    self.current_size_bytes = self.current_size_bytes.saturating_sub(entry.size);
                    // Best-effort delete of the cached file.
                    let _ = std::fs::remove_file(&entry.local_path);
                    tracing::debug!("Evicted cache entry: {}", entry.remote_path);
                }
            } else {
                break;
            }
        }
    }
}

fn now_millis() -> u64 {
    SystemTime::now()
        .duration_since(SystemTime::UNIX_EPOCH)
        .unwrap_or_default()
        .as_millis() as u64
}

#[cfg(test)]
mod tests {
    use super::*;

    fn test_cache_dir(name: &str) -> PathBuf {
        let dir = std::env::temp_dir().join(format!(
            "ue-cache-test-{}-{}",
            std::process::id(),
            name
        ));
        let _ = std::fs::remove_dir_all(&dir);
        std::fs::create_dir_all(&dir).unwrap();
        dir
    }

    #[test]
    fn put_and_get() {
        let dir = test_cache_dir("put_and_get");
        let mut cache = RemoteCache::new(dir.clone());

        let path = cache
            .put("conn1", "/remote/file.txt", b"hello world", 1000, 11)
            .unwrap();

        assert!(path.exists());
        assert_eq!(std::fs::read_to_string(&path).unwrap(), "hello world");

        let entry = cache.get("conn1", "/remote/file.txt", 1000, 11).unwrap();
        assert_eq!(entry.size, 11);

        // Cleanup
        let _ = std::fs::remove_dir_all(&dir);
    }

    #[test]
    fn cache_invalidated_on_mtime_change() {
        let dir = test_cache_dir("mtime_change");
        let mut cache = RemoteCache::new(dir.clone());

        cache
            .put("conn1", "/remote/file.txt", b"data", 1000, 4)
            .unwrap();

        // Different mtime → cache miss.
        assert!(cache.get("conn1", "/remote/file.txt", 2000, 4).is_none());

        let _ = std::fs::remove_dir_all(&dir);
    }

    #[test]
    fn cache_invalidated_on_size_change() {
        let dir = test_cache_dir("size_change");
        let mut cache = RemoteCache::new(dir.clone());

        cache
            .put("conn1", "/remote/file.txt", b"data", 1000, 4)
            .unwrap();

        // Different size → cache miss.
        assert!(cache.get("conn1", "/remote/file.txt", 1000, 99).is_none());

        let _ = std::fs::remove_dir_all(&dir);
    }

    #[test]
    fn lru_eviction() {
        let dir = test_cache_dir("lru_eviction");
        let mut cache = RemoteCache {
            cache_dir: dir.clone(),
            entries: HashMap::new(),
            max_size_bytes: 20, // tiny cap
            current_size_bytes: 0,
        };

        // Put 15 bytes.
        cache
            .put("c", "/a.txt", b"aaaaaaaaaaaaaaa", 1, 15)
            .unwrap();
        assert_eq!(cache.entries.len(), 1);

        // Put another 10 bytes — exceeds 20-byte cap, should evict /a.txt.
        cache
            .put("c", "/b.txt", b"bbbbbbbbbb", 1, 10)
            .unwrap();

        assert_eq!(cache.entries.len(), 1);
        assert!(cache.entries.contains_key("c:/b.txt"));
        assert!(!cache.entries.contains_key("c:/a.txt"));

        let _ = std::fs::remove_dir_all(&dir);
    }

    #[test]
    fn preserves_extension() {
        let dir = test_cache_dir("preserves_ext");
        let cache = RemoteCache::new(dir.clone());

        let path = cache.local_path_for("conn1", "/path/to/data.json");
        assert_eq!(path.extension().unwrap(), "json");

        let path2 = cache.local_path_for("conn1", "/noext");
        assert_eq!(path2.extension().unwrap(), "dat");

        let _ = std::fs::remove_dir_all(&dir);
    }
}
