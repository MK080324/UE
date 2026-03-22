use std::path::PathBuf;

use serde::Serialize;
use tauri::State;

use crate::document::buffer::EditOp;
use crate::error::{AppError, AppResult};
use crate::state::AppState;

#[derive(Debug, Serialize)]
pub struct EditResponse {
    pub success: bool,
    pub total_lines: usize,
}

/// Apply a batch of edit operations to the Ropey shadow buffer.
///
/// The frontend sends edits after a 50ms debounce window.
///
/// In large-file mode the frontend passes `viewport_start` (a 0-based line
/// number).  The edit offsets (`from`/`to`) are then relative to the char
/// position at that line, and the backend converts them to global Ropey
/// offsets before applying.
#[tauri::command]
pub fn apply_edits(
    path: String,
    edits: Vec<EditOp>,
    viewport_start: Option<usize>,
    state: State<'_, AppState>,
) -> AppResult<EditResponse> {
    let file_path = PathBuf::from(&path);

    let mut docs = state
        .documents
        .lock()
        .map_err(|e| AppError::Other(format!("Lock poisoned: {e}")))?;

    let doc = docs
        .get_mut(&file_path)
        .ok_or_else(|| AppError::DocumentNotFound(path.clone()))?;

    // Convert viewport-relative offsets to global offsets when needed.
    let base_offset = match viewport_start {
        Some(vp_line) => doc.buffer.line_to_char_idx(vp_line)?,
        None => 0,
    };

    if base_offset == 0 {
        doc.buffer.apply_edits(&edits)?;
    } else {
        let adjusted: Vec<EditOp> = edits
            .iter()
            .map(|e| EditOp {
                from: e.from + base_offset,
                to: e.to + base_offset,
                insert: e.insert.clone(),
            })
            .collect();
        doc.buffer.apply_edits(&adjusted)?;
    }

    let total_lines = doc.buffer.line_count();
    Ok(EditResponse {
        success: true,
        total_lines,
    })
}
