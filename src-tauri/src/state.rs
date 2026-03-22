use std::collections::HashMap;
use std::path::PathBuf;
use std::sync::atomic::AtomicBool;
use std::sync::{Arc, Mutex};

use crate::document::DocumentBuffer;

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
}

/// Application-wide state managing all open documents.
pub struct AppState {
    pub documents: Mutex<HashMap<PathBuf, DocumentState>>,
    /// Active background searches keyed by request_id.
    /// The `AtomicBool` is set to `true` to cancel.
    pub active_searches: Mutex<HashMap<String, Arc<AtomicBool>>>,
}

impl AppState {
    pub fn new() -> Self {
        Self {
            documents: Mutex::new(HashMap::new()),
            active_searches: Mutex::new(HashMap::new()),
        }
    }
}

impl Default for AppState {
    fn default() -> Self {
        Self::new()
    }
}
