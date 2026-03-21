use std::path::PathBuf;

use serde::Serialize;
use tauri::State;

use crate::document::buffer::EditOp;
use crate::error::{AppError, AppResult};
use crate::state::AppState;

#[derive(Debug, Serialize)]
pub struct EditResponse {
    pub success: bool,
}

/// Apply a batch of edit operations to the Ropey shadow buffer.
///
/// The frontend sends edits after a 50ms debounce window.
#[tauri::command]
pub fn apply_edits(
    path: String,
    edits: Vec<EditOp>,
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

    doc.buffer.apply_edits(&edits)?;

    Ok(EditResponse { success: true })
}
