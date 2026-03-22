use std::path::PathBuf;
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::Arc;

use serde::Serialize;
use tauri::{AppHandle, Emitter, State};

use crate::document::buffer::EditOp;
use crate::error::{AppError, AppResult};
use crate::search::engine::{self, SearchMatch};
use crate::state::{AppState, FileMode};

/// Batch size for streaming search results.
const SEARCH_BATCH_SIZE: usize = 100;

#[derive(Debug, Serialize)]
pub struct SearchStartResponse {
    pub request_id: String,
}

#[derive(Debug, Serialize)]
pub struct CancelSearchResponse {
    pub success: bool,
}

#[derive(Debug, Clone, Serialize)]
pub struct SearchResultPayload {
    pub request_id: String,
    pub matches: Vec<SearchMatch>,
    pub is_final: bool,
    pub total_matches: usize,
}

#[derive(Debug, Serialize)]
pub struct ReplaceResponse {
    pub count: usize,
    pub total_lines: usize,
}

/// Start an asynchronous file search.  Returns immediately with a `request_id`.
/// Results are streamed via the `search-results` event.
#[tauri::command]
pub fn search_file(
    path: String,
    query: String,
    is_regex: bool,
    case_sensitive: bool,
    app: AppHandle,
    state: State<'_, AppState>,
) -> AppResult<SearchStartResponse> {
    let request_id = uuid::Uuid::new_v4().to_string();
    let file_path = PathBuf::from(&path);

    // Build regex early so we can report errors synchronously.
    let re = engine::build_regex(&query, is_regex, case_sensitive)?;

    // Clone the rope (O(1)) for the background thread.
    let rope_clone = {
        let docs = state
            .documents
            .lock()
            .map_err(|e| AppError::Other(format!("Lock poisoned: {e}")))?;
        let doc = docs
            .get(&file_path)
            .ok_or_else(|| AppError::DocumentNotFound(path.clone()))?;
        doc.buffer.rope().clone()
    };

    // Set up cancellation.
    let cancel = Arc::new(AtomicBool::new(false));
    {
        let mut searches = state
            .active_searches
            .lock()
            .map_err(|e| AppError::Other(format!("Lock poisoned: {e}")))?;
        searches.insert(request_id.clone(), cancel.clone());
    }

    let rid = request_id.clone();
    std::thread::spawn(move || {
        engine::search_rope_lines(
            &rope_clone,
            &re,
            &cancel,
            SEARCH_BATCH_SIZE,
            |batch, total, is_final| {
                let payload = SearchResultPayload {
                    request_id: rid.clone(),
                    matches: batch.to_vec(),
                    is_final,
                    total_matches: total,
                };
                let _ = app.emit("search-results", &payload);
            },
        );
    });

    Ok(SearchStartResponse { request_id })
}

/// Cancel a running search by request_id.
#[tauri::command]
pub fn cancel_search(
    request_id: String,
    state: State<'_, AppState>,
) -> AppResult<CancelSearchResponse> {
    let searches = state
        .active_searches
        .lock()
        .map_err(|e| AppError::Other(format!("Lock poisoned: {e}")))?;

    if let Some(cancel) = searches.get(&request_id) {
        cancel.store(true, Ordering::Relaxed);
    }

    Ok(CancelSearchResponse { success: true })
}

/// Replace all occurrences of a pattern in the document.
#[tauri::command]
pub fn replace_all(
    path: String,
    query: String,
    replacement: String,
    is_regex: bool,
    case_sensitive: bool,
    state: State<'_, AppState>,
) -> AppResult<ReplaceResponse> {
    let re = engine::build_regex(&query, is_regex, case_sensitive)?;
    let file_path = PathBuf::from(&path);

    // Step 1: Clone rope to build edits without holding the lock.
    let (rope_clone, is_large) = {
        let docs = state
            .documents
            .lock()
            .map_err(|e| AppError::Other(format!("Lock poisoned: {e}")))?;
        let doc = docs
            .get(&file_path)
            .ok_or_else(|| AppError::DocumentNotFound(path.clone()))?;
        (doc.buffer.rope().clone(), doc.mode == FileMode::Large)
    };

    // Step 2: Find all matches and build edit ops.
    let text = rope_clone.to_string();
    let mut edits = Vec::new();
    let mut count = 0usize;

    for caps in re.captures_iter(&text) {
        let mat = caps.get(0).unwrap();
        let mut expanded = String::new();
        caps.expand(&replacement, &mut expanded);

        edits.push(EditOp {
            from: rope_clone.byte_to_char(mat.start()),
            to: rope_clone.byte_to_char(mat.end()),
            insert: expanded,
        });
        count += 1;
    }

    // Step 3: Apply edits.
    let total_lines = if !edits.is_empty() {
        let mut docs = state
            .documents
            .lock()
            .map_err(|e| AppError::Other(format!("Lock poisoned: {e}")))?;
        let doc = docs
            .get_mut(&file_path)
            .ok_or_else(|| AppError::DocumentNotFound(path.clone()))?;

        if is_large {
            doc.buffer.apply_edits_with_history(&edits)?;
        } else {
            doc.buffer.apply_edits(&edits)?;
        }
        doc.parse_version += 1;
        doc.buffer.line_count()
    } else {
        let docs = state
            .documents
            .lock()
            .map_err(|e| AppError::Other(format!("Lock poisoned: {e}")))?;
        let doc = docs
            .get(&file_path)
            .ok_or_else(|| AppError::DocumentNotFound(path.clone()))?;
        doc.buffer.line_count()
    };

    Ok(ReplaceResponse { count, total_lines })
}
