use std::path::PathBuf;

use serde::Serialize;
use tauri::{AppHandle, Manager};

use crate::commands::file::{OpenFileResponse, INITIAL_VIEWPORT_LINES, LARGE_FILE_THRESHOLD};
use crate::document::swap::{self, SwapFileInfo};
use crate::document::DocumentBuffer;
use crate::error::{AppError, AppResult};
use crate::state::{AppState, DocumentState, FileMode};

#[derive(Debug, Serialize)]
pub struct SwapFilesResponse {
    pub files: Vec<SwapFileInfo>,
}

#[derive(Debug, Serialize)]
pub struct DiscardSwapResponse {
    pub success: bool,
}

/// List all existing swap files (for crash recovery on startup).
#[tauri::command]
pub fn get_swap_files(app: AppHandle) -> AppResult<SwapFilesResponse> {
    let swap_dir = swap_dir_path(&app);
    let files = swap::scan_swap_dir(&swap_dir);
    Ok(SwapFilesResponse { files })
}

/// Recover a swap file: load its content and register as an open document.
///
/// Returns the same structure as `open_file`.
#[tauri::command]
pub fn recover_swap_file(
    swap_path: String,
    state: tauri::State<'_, AppState>,
) -> AppResult<OpenFileResponse> {
    let swap_path_buf = PathBuf::from(&swap_path);

    let (meta, content) = swap::read_swap(&swap_path_buf)?;

    let original_path = PathBuf::from(&meta.original_path);
    let language = crate::document::loader::detect_language(&original_path);
    let buffer = DocumentBuffer::from_str(&content);
    let line_count = buffer.line_count();
    let file_size = content.len() as u64;

    let is_large = file_size >= LARGE_FILE_THRESHOLD;

    let (response_content, viewport_start, viewport_end) = if is_large {
        let vp_end = INITIAL_VIEWPORT_LINES.min(line_count);
        let vp_content = buffer.get_lines_text(0, vp_end)?;
        (vp_content, Some(0usize), Some(vp_end))
    } else {
        (content, None, None)
    };

    // Register in document state.
    {
        let mut docs = state
            .documents
            .lock()
            .map_err(|e| AppError::Other(format!("Lock poisoned: {e}")))?;

        docs.insert(
            original_path.clone(),
            DocumentState {
                buffer,
                encoding: meta.encoding.clone(),
                path: original_path,
                mode: if is_large {
                    FileMode::Large
                } else {
                    FileMode::Standard
                },
                parse_version: 0,
                dirty: true, // Mark as dirty since it's recovered from swap
            },
        );
    }

    // Delete the swap file after successful recovery.
    swap::delete_swap(&swap_path_buf)?;

    Ok(OpenFileResponse {
        content: response_content,
        language: language.to_string(),
        encoding: meta.encoding,
        file_size,
        line_count,
        mode: if is_large { "large" } else { "standard" }.to_string(),
        viewport_start,
        viewport_end,
    })
}

/// Discard a swap file (user chose not to recover).
#[tauri::command]
pub fn discard_swap_file(swap_path: String) -> AppResult<DiscardSwapResponse> {
    let swap_path_buf = PathBuf::from(&swap_path);
    swap::delete_swap(&swap_path_buf)?;
    Ok(DiscardSwapResponse { success: true })
}

pub fn swap_dir_path(app: &AppHandle) -> PathBuf {
    app.path()
        .app_data_dir()
        .unwrap_or_else(|_| {
            dirs::data_dir()
                .unwrap_or_else(std::env::temp_dir)
                .join("ultimate-editor")
        })
        .join("swap")
}
