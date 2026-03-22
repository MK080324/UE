use std::path::PathBuf;

use serde::Serialize;
use tauri::{AppHandle, Emitter, State};

use crate::document::buffer::EditOp;
use crate::error::{AppError, AppResult};
use crate::state::{AppState, FileMode};

#[derive(Debug, Serialize)]
pub struct EditResponse {
    pub success: bool,
    pub total_lines: usize,
}

#[derive(Debug, Serialize)]
pub struct UndoRedoResponse {
    pub success: bool,
    pub content: String,
    pub start_line: usize,
    pub end_line: usize,
    pub total_lines: usize,
}

/// Payload broadcast to other windows when a file is edited.
#[derive(Debug, Clone, Serialize)]
struct FileChangedPayload {
    pub path: String,
    pub window_id: String,
    pub changes: Vec<EditOp>,
}

/// Half the viewport window returned around an undo/redo affected area.
const UNDO_VIEWPORT_HALF: usize = 250;

/// Apply a batch of edit operations to the Ropey shadow buffer.
///
/// The frontend sends edits after a 50ms debounce window.
///
/// In large-file mode the frontend passes `viewport_start` (a 0-based line
/// number).  The edit offsets (`from`/`to`) are then relative to the char
/// position at that line, and the backend converts them to global Ropey
/// offsets before applying.
///
/// If `window_id` is provided, a `file-changed` event is broadcast to all
/// windows so other views of the same file can update.
#[tauri::command]
pub fn apply_edits(
    path: String,
    edits: Vec<EditOp>,
    viewport_start: Option<usize>,
    window_id: Option<String>,
    app: AppHandle,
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

    let final_edits: Vec<EditOp> = if base_offset == 0 {
        edits.clone()
    } else {
        edits
            .iter()
            .map(|e| EditOp {
                from: e.from + base_offset,
                to: e.to + base_offset,
                insert: e.insert.clone(),
            })
            .collect()
    };

    if doc.mode == FileMode::Large {
        doc.buffer.apply_edits_with_history(&final_edits)?;
    } else {
        doc.buffer.apply_edits(&final_edits)?;
    }

    doc.parse_version += 1;
    doc.dirty = true;

    let total_lines = doc.buffer.line_count();

    // Broadcast file-changed event for multi-window sync.
    if let Some(wid) = window_id {
        let _ = app.emit(
            "file-changed",
            &FileChangedPayload {
                path,
                window_id: wid,
                changes: edits,
            },
        );
    }

    Ok(EditResponse {
        success: true,
        total_lines,
    })
}

/// Undo the most recent edit group (large-file mode).
///
/// Returns the affected viewport text so the frontend can update its view.
#[tauri::command]
pub fn undo(path: String, state: State<'_, AppState>) -> AppResult<UndoRedoResponse> {
    let file_path = PathBuf::from(&path);

    let mut docs = state
        .documents
        .lock()
        .map_err(|e| AppError::Other(format!("Lock poisoned: {e}")))?;

    let doc = docs
        .get_mut(&file_path)
        .ok_or_else(|| AppError::DocumentNotFound(path.clone()))?;

    let range = match doc.buffer.undo() {
        Some(r) => r,
        None => {
            let total_lines = doc.buffer.line_count();
            return Ok(UndoRedoResponse {
                success: false,
                content: String::new(),
                start_line: 0,
                end_line: 0,
                total_lines,
            });
        }
    };

    doc.parse_version += 1;
    doc.dirty = true;

    build_undo_redo_response(doc, range)
}

/// Redo the most recently undone edit group (large-file mode).
#[tauri::command]
pub fn redo(path: String, state: State<'_, AppState>) -> AppResult<UndoRedoResponse> {
    let file_path = PathBuf::from(&path);

    let mut docs = state
        .documents
        .lock()
        .map_err(|e| AppError::Other(format!("Lock poisoned: {e}")))?;

    let doc = docs
        .get_mut(&file_path)
        .ok_or_else(|| AppError::DocumentNotFound(path.clone()))?;

    let range = match doc.buffer.redo() {
        Some(r) => r,
        None => {
            let total_lines = doc.buffer.line_count();
            return Ok(UndoRedoResponse {
                success: false,
                content: String::new(),
                start_line: 0,
                end_line: 0,
                total_lines,
            });
        }
    };

    doc.parse_version += 1;
    doc.dirty = true;

    build_undo_redo_response(doc, range)
}

/// Build an `UndoRedoResponse` centred on the affected character range.
fn build_undo_redo_response(
    doc: &crate::state::DocumentState,
    range: crate::document::history::AffectedRange,
) -> AppResult<UndoRedoResponse> {
    let total_lines = doc.buffer.line_count();
    let affected_line = doc.buffer.char_to_line(range.char_start);

    let start_line = affected_line.saturating_sub(UNDO_VIEWPORT_HALF);
    let end_line = (affected_line + UNDO_VIEWPORT_HALF).min(total_lines);

    let content = doc.buffer.get_lines_text(start_line, end_line)?;

    Ok(UndoRedoResponse {
        success: true,
        content,
        start_line,
        end_line,
        total_lines,
    })
}
