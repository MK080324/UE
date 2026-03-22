use std::path::PathBuf;

use serde::Serialize;
use tauri::State;

use crate::error::{AppError, AppResult};
use crate::state::AppState;

/// Half the viewport window used by `goto_line` to center on the target line.
const VIEWPORT_HALF: usize = 250;

#[derive(Debug, Serialize)]
pub struct ViewportResponse {
    pub content: String,
    pub start_line: usize,
    pub end_line: usize,
    pub total_lines: usize,
}

#[derive(Debug, Serialize)]
pub struct LineCountResponse {
    pub line_count: usize,
}

/// Get the text content for a range of lines.
///
/// `start_line` and `end_line` are 0-based; the range is half-open [start, end).
/// `end_line` is clamped to the total number of lines.
#[tauri::command]
pub fn get_viewport(
    path: String,
    start_line: usize,
    end_line: usize,
    state: State<'_, AppState>,
) -> AppResult<ViewportResponse> {
    let file_path = PathBuf::from(&path);

    let docs = state
        .documents
        .lock()
        .map_err(|e| AppError::Other(format!("Lock poisoned: {e}")))?;

    let doc = docs
        .get(&file_path)
        .ok_or_else(|| AppError::DocumentNotFound(path.clone()))?;

    let total_lines = doc.buffer.line_count();
    let clamped_end = end_line.min(total_lines);
    let content = doc.buffer.get_lines_text(start_line, clamped_end)?;

    Ok(ViewportResponse {
        content,
        start_line,
        end_line: clamped_end,
        total_lines,
    })
}

/// Get the total number of lines in a document.
#[tauri::command]
pub fn get_line_count(
    path: String,
    state: State<'_, AppState>,
) -> AppResult<LineCountResponse> {
    let file_path = PathBuf::from(&path);

    let docs = state
        .documents
        .lock()
        .map_err(|e| AppError::Other(format!("Lock poisoned: {e}")))?;

    let doc = docs
        .get(&file_path)
        .ok_or_else(|| AppError::DocumentNotFound(path.clone()))?;

    Ok(LineCountResponse {
        line_count: doc.buffer.line_count(),
    })
}

/// Jump to a specific line number (0-based) and return approximately 500 lines
/// of context centred on that line.
#[tauri::command]
pub fn goto_line(
    path: String,
    line: usize,
    state: State<'_, AppState>,
) -> AppResult<ViewportResponse> {
    let file_path = PathBuf::from(&path);

    let docs = state
        .documents
        .lock()
        .map_err(|e| AppError::Other(format!("Lock poisoned: {e}")))?;

    let doc = docs
        .get(&file_path)
        .ok_or_else(|| AppError::DocumentNotFound(path.clone()))?;

    let total_lines = doc.buffer.line_count();

    if line >= total_lines {
        return Err(AppError::Other(format!(
            "Line {} out of bounds (document has {} lines)",
            line, total_lines
        )));
    }

    let start_line = line.saturating_sub(VIEWPORT_HALF);
    let end_line = (line + VIEWPORT_HALF).min(total_lines);

    let content = doc.buffer.get_lines_text(start_line, end_line)?;

    Ok(ViewportResponse {
        content,
        start_line,
        end_line,
        total_lines,
    })
}
