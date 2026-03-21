use std::collections::HashMap;
use std::path::PathBuf;
use std::sync::Mutex;

use crate::document::DocumentBuffer;

/// State for a single opened document.
pub struct DocumentState {
    /// The Ropey-backed text buffer (shadow copy).
    pub buffer: DocumentBuffer,
    /// Original encoding detected when loading.
    pub encoding: String,
    /// Absolute path of the file.
    #[allow(dead_code)]
    pub path: PathBuf,
}

/// Application-wide state managing all open documents.
pub struct AppState {
    pub documents: Mutex<HashMap<PathBuf, DocumentState>>,
}

impl AppState {
    pub fn new() -> Self {
        Self {
            documents: Mutex::new(HashMap::new()),
        }
    }
}

impl Default for AppState {
    fn default() -> Self {
        Self::new()
    }
}
