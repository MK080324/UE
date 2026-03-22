use std::collections::HashMap;
use std::path::PathBuf;
use std::sync::atomic::AtomicBool;
use std::sync::{Arc, Mutex};

use crate::document::DocumentBuffer;
use crate::remote::cache::RemoteCache;
use crate::remote::sftp::SftpConnection;

/// Whether a file was opened in standard (< 30 MB) or large (>= 30 MB) mode.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum FileMode {
    Standard,
    Large,
}

/// State for a single opened document.
pub struct DocumentState {
    /// The Ropey-backed text buffer (shadow copy).
    pub buffer: DocumentBuffer,
    /// Original encoding detected when loading.
    pub encoding: String,
    /// Absolute path of the file.
    pub path: PathBuf,
    /// Opening mode.
    pub mode: FileMode,
    /// Monotonically increasing version counter for syntax parsing.
    pub parse_version: u64,
    /// Whether the document has unsaved changes since last swap write.
    pub dirty: bool,
}

/// Application-wide state managing all open documents.
pub struct AppState {
    pub documents: Mutex<HashMap<PathBuf, DocumentState>>,
    /// Active background searches keyed by request_id.
    /// The `AtomicBool` is set to `true` to cancel.
    pub active_searches: Mutex<HashMap<String, Arc<AtomicBool>>>,
    /// Active remote SSH/SFTP connections keyed by connection_id.
    pub remote_connections: tokio::sync::Mutex<HashMap<String, SftpConnection>>,
    /// LRU cache for downloaded remote files.
    pub remote_cache: Mutex<RemoteCache>,
    /// Directory for swap files.
    pub swap_dir: PathBuf,
}

impl AppState {
    pub fn new() -> Self {
        let base_dir = dirs::data_dir()
            .unwrap_or_else(std::env::temp_dir)
            .join("ultimate-editor");

        let cache_dir = dirs::cache_dir()
            .unwrap_or_else(std::env::temp_dir)
            .join("ultimate-editor")
            .join("remote-cache");

        Self {
            documents: Mutex::new(HashMap::new()),
            active_searches: Mutex::new(HashMap::new()),
            remote_connections: tokio::sync::Mutex::new(HashMap::new()),
            remote_cache: Mutex::new(RemoteCache::new(cache_dir)),
            swap_dir: base_dir.join("swap"),
        }
    }
}

impl Default for AppState {
    fn default() -> Self {
        Self::new()
    }
}
