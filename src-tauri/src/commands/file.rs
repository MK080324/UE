use std::path::PathBuf;

use serde::Serialize;
use tauri::State;

use crate::document::{self, DocumentBuffer, LoadedDocument};
use crate::error::AppResult;
use crate::state::{AppState, DocumentState};

#[derive(Debug, Serialize)]
pub struct OpenFileResponse {
    pub content: String,
    pub language: String,
    pub encoding: String,
    pub file_size: u64,
    pub line_count: usize,
    pub mode: String,
}

#[derive(Debug, Serialize)]
pub struct SaveResponse {
    pub success: bool,
}

#[derive(Debug, Serialize)]
pub struct DirEntry {
    pub name: String,
    pub path: String,
    pub is_dir: bool,
    pub size: Option<u64>,
}

#[derive(Debug, Serialize)]
pub struct ListDirResponse {
    pub entries: Vec<DirEntry>,
}

/// Open a file: load from disk, detect encoding, build Ropey buffer.
#[tauri::command]
pub fn open_file(path: String, state: State<'_, AppState>) -> AppResult<OpenFileResponse> {
    let file_path = PathBuf::from(&path);

    let LoadedDocument {
        content,
        encoding,
        file_size,
    } = document::load_file(&file_path)?;

    let language = document::loader::detect_language(&file_path);
    let buffer = DocumentBuffer::from_str(&content);
    let line_count = buffer.line_count();

    // Store in app state.
    let mut docs = state
        .documents
        .lock()
        .map_err(|e| crate::error::AppError::Other(format!("Lock poisoned: {e}")))?;

    docs.insert(
        file_path.clone(),
        DocumentState {
            buffer,
            encoding: encoding.to_string(),
            path: file_path,
        },
    );

    Ok(OpenFileResponse {
        content,
        language: language.to_string(),
        encoding: encoding.to_string(),
        file_size,
        line_count,
        mode: "standard".to_string(),
    })
}

/// Save a file: re-encode and atomic write.
#[tauri::command]
pub fn save_file(
    path: String,
    content: String,
    state: State<'_, AppState>,
) -> AppResult<SaveResponse> {
    let file_path = PathBuf::from(&path);

    let encoding = {
        let docs = state
            .documents
            .lock()
            .map_err(|e| crate::error::AppError::Other(format!("Lock poisoned: {e}")))?;

        docs.get(&file_path)
            .map(|doc| doc.encoding.clone())
            .unwrap_or_else(|| "UTF-8".to_string())
    };

    document::save_file(&file_path, &content, &encoding)?;

    // Update the shadow buffer with the saved content.
    let mut docs = state
        .documents
        .lock()
        .map_err(|e| crate::error::AppError::Other(format!("Lock poisoned: {e}")))?;

    if let Some(doc) = docs.get_mut(&file_path) {
        doc.buffer.set_content(&content);
    }

    Ok(SaveResponse { success: true })
}

/// List directory entries, respecting .gitignore via the `ignore` crate.
#[tauri::command]
pub fn list_directory(path: String) -> AppResult<ListDirResponse> {
    let dir_path = PathBuf::from(&path);

    if !dir_path.is_dir() {
        return Err(crate::error::AppError::Io(std::io::Error::new(
            std::io::ErrorKind::NotFound,
            format!("Not a directory: {}", dir_path.display()),
        )));
    }

    let mut entries = Vec::new();

    // Use ignore crate's WalkBuilder for .gitignore support, depth 1 for listing.
    let walker = ignore::WalkBuilder::new(&dir_path)
        .max_depth(Some(1))
        .hidden(false)
        .build();

    for result in walker {
        let entry = match result {
            Ok(e) => e,
            Err(err) => {
                tracing::warn!("Error walking directory: {err}");
                continue;
            }
        };

        // Skip the root directory itself.
        if entry.path() == dir_path {
            continue;
        }

        let metadata = match entry.metadata() {
            Ok(m) => m,
            Err(err) => {
                tracing::warn!("Cannot read metadata for {}: {err}", entry.path().display());
                continue;
            }
        };

        let name = entry.file_name().to_string_lossy().to_string();

        let is_dir = metadata.is_dir();
        let size = if is_dir { None } else { Some(metadata.len()) };

        entries.push(DirEntry {
            name,
            path: entry.path().to_string_lossy().to_string(),
            is_dir,
            size,
        });
    }

    // Sort: directories first, then alphabetical.
    entries.sort_by(|a, b| {
        b.is_dir
            .cmp(&a.is_dir)
            .then_with(|| a.name.to_lowercase().cmp(&b.name.to_lowercase()))
    });

    Ok(ListDirResponse { entries })
}
