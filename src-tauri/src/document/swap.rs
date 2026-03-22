use std::path::{Path, PathBuf};
use std::time::SystemTime;

use serde::{Deserialize, Serialize};

use crate::error::AppResult;

/// Metadata stored alongside each swap file.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct SwapMetadata {
    pub original_path: String,
    pub encoding: String,
    /// Unix timestamp (seconds) when the swap file was written.
    pub timestamp: u64,
}

/// Info returned when scanning swap files.
#[derive(Debug, Clone, Serialize)]
pub struct SwapFileInfo {
    pub original_path: String,
    pub swap_path: String,
    pub modified_time: String,
}

/// Write a swap file for the given document.
///
/// The swap directory contains pairs of files:
///   - `<hash>.swap` — raw document content
///   - `<hash>.meta` — JSON metadata (original path, encoding, timestamp)
pub fn write_swap(
    swap_dir: &Path,
    original_path: &Path,
    content: &str,
    encoding: &str,
) -> AppResult<PathBuf> {
    std::fs::create_dir_all(swap_dir)?;

    let hash = blake3::hash(original_path.to_string_lossy().as_bytes());
    let hex = hash.to_hex();

    let swap_path = swap_dir.join(format!("{hex}.swap"));
    let meta_path = swap_dir.join(format!("{hex}.meta"));

    let meta = SwapMetadata {
        original_path: original_path.to_string_lossy().to_string(),
        encoding: encoding.to_string(),
        timestamp: now_secs(),
    };

    // Write content first, then metadata.
    std::fs::write(&swap_path, content)?;
    let meta_json = serde_json::to_string(&meta)?;
    std::fs::write(&meta_path, meta_json)?;

    Ok(swap_path)
}

/// Read a swap file and its metadata.
pub fn read_swap(swap_path: &Path) -> AppResult<(SwapMetadata, String)> {
    let content = std::fs::read_to_string(swap_path)?;

    // Derive the meta path from the swap path.
    let meta_path = swap_path.with_extension("meta");
    let meta_json = std::fs::read_to_string(&meta_path)?;
    let meta: SwapMetadata = serde_json::from_str(&meta_json)?;

    Ok((meta, content))
}

/// Scan the swap directory for existing swap files.
pub fn scan_swap_dir(swap_dir: &Path) -> Vec<SwapFileInfo> {
    let mut results = Vec::new();

    let entries = match std::fs::read_dir(swap_dir) {
        Ok(e) => e,
        Err(_) => return results,
    };

    for entry in entries.flatten() {
        let path = entry.path();
        if path.extension().and_then(|e| e.to_str()) != Some("swap") {
            continue;
        }

        let meta_path = path.with_extension("meta");
        if !meta_path.exists() {
            continue;
        }

        let meta_json = match std::fs::read_to_string(&meta_path) {
            Ok(s) => s,
            Err(_) => continue,
        };

        let meta: SwapMetadata = match serde_json::from_str(&meta_json) {
            Ok(m) => m,
            Err(_) => continue,
        };

        results.push(SwapFileInfo {
            original_path: meta.original_path,
            swap_path: path.to_string_lossy().to_string(),
            modified_time: meta.timestamp.to_string(),
        });
    }

    results
}

/// Delete a swap file and its metadata file.
pub fn delete_swap(swap_path: &Path) -> AppResult<()> {
    let meta_path = swap_path.with_extension("meta");
    let _ = std::fs::remove_file(swap_path);
    let _ = std::fs::remove_file(&meta_path);
    Ok(())
}

/// Delete the swap file for a given original path.
pub fn delete_swap_for_path(swap_dir: &Path, original_path: &Path) {
    let hash = blake3::hash(original_path.to_string_lossy().as_bytes());
    let hex = hash.to_hex();
    let swap_path = swap_dir.join(format!("{hex}.swap"));
    let meta_path = swap_dir.join(format!("{hex}.meta"));
    let _ = std::fs::remove_file(swap_path);
    let _ = std::fs::remove_file(meta_path);
}

fn now_secs() -> u64 {
    SystemTime::now()
        .duration_since(SystemTime::UNIX_EPOCH)
        .unwrap_or_default()
        .as_secs()
}

#[cfg(test)]
mod tests {
    use super::*;

    fn test_swap_dir(name: &str) -> PathBuf {
        let dir = std::env::temp_dir().join(format!(
            "ue-swap-test-{}-{}",
            std::process::id(),
            name
        ));
        let _ = std::fs::remove_dir_all(&dir);
        std::fs::create_dir_all(&dir).unwrap();
        dir
    }

    #[test]
    fn write_and_read_swap() {
        let dir = test_swap_dir("write_read");
        let original = Path::new("/tmp/test-file.json");

        let swap_path = write_swap(&dir, original, "hello world", "UTF-8").unwrap();
        assert!(swap_path.exists());
        assert!(swap_path.with_extension("meta").exists());

        let (meta, content) = read_swap(&swap_path).unwrap();
        assert_eq!(meta.original_path, "/tmp/test-file.json");
        assert_eq!(meta.encoding, "UTF-8");
        assert_eq!(content, "hello world");

        let _ = std::fs::remove_dir_all(&dir);
    }

    #[test]
    fn scan_empty_dir() {
        let dir = test_swap_dir("scan_empty");
        let files = scan_swap_dir(&dir);
        assert!(files.is_empty());

        let _ = std::fs::remove_dir_all(&dir);
    }

    #[test]
    fn scan_with_files() {
        let dir = test_swap_dir("scan_files");

        write_swap(&dir, Path::new("/a.txt"), "aaa", "UTF-8").unwrap();
        write_swap(&dir, Path::new("/b.txt"), "bbb", "UTF-8").unwrap();

        let files = scan_swap_dir(&dir);
        assert_eq!(files.len(), 2);

        let _ = std::fs::remove_dir_all(&dir);
    }

    #[test]
    fn delete_swap_file() {
        let dir = test_swap_dir("delete");
        let original = Path::new("/tmp/delete-test.txt");

        let swap_path = write_swap(&dir, original, "data", "UTF-8").unwrap();
        assert!(swap_path.exists());

        delete_swap(&swap_path).unwrap();
        assert!(!swap_path.exists());
        assert!(!swap_path.with_extension("meta").exists());

        let _ = std::fs::remove_dir_all(&dir);
    }

    #[test]
    fn delete_swap_for_path_works() {
        let dir = test_swap_dir("delete_for_path");
        let original = Path::new("/tmp/my-file.txt");

        let swap_path = write_swap(&dir, original, "content", "UTF-8").unwrap();
        assert!(swap_path.exists());

        delete_swap_for_path(&dir, original);
        assert!(!swap_path.exists());

        let _ = std::fs::remove_dir_all(&dir);
    }
}
