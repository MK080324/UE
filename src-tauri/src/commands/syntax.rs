use std::path::PathBuf;

use serde::Serialize;
use tauri::{AppHandle, Emitter, State};

use crate::document::loader;
use crate::error::{AppError, AppResult};
use crate::state::AppState;
use crate::syntax::parser::{self, SyntaxToken};

#[derive(Debug, Clone, Serialize)]
pub struct SyntaxTokensPayload {
    pub path: String,
    pub tokens: Vec<SyntaxToken>,
    pub version: u64,
}

/// Request syntax tokens for a viewport range.
///
/// The command returns immediately; tokens are delivered asynchronously via
/// the `syntax-tokens` event.
#[tauri::command]
pub fn request_syntax_tokens(
    path: String,
    start_line: usize,
    end_line: usize,
    app: AppHandle,
    state: State<'_, AppState>,
) -> AppResult<()> {
    let file_path = PathBuf::from(&path);

    let (text, language, version) = {
        let docs = state
            .documents
            .lock()
            .map_err(|e| AppError::Other(format!("Lock poisoned: {e}")))?;
        let doc = docs
            .get(&file_path)
            .ok_or_else(|| AppError::DocumentNotFound(path.clone()))?;

        let total = doc.buffer.line_count();
        let clamped_end = end_line.min(total);
        let text = doc.buffer.get_lines_text(start_line, clamped_end)?;
        let language = loader::detect_language(&doc.path).to_string();
        (text, language, doc.parse_version)
    };

    let path_clone = path.clone();
    std::thread::spawn(move || {
        let tokens = parser::parse_viewport(&text, &language, start_line);
        let payload = SyntaxTokensPayload {
            path: path_clone,
            tokens,
            version,
        };
        if let Err(e) = app.emit("syntax-tokens", &payload) {
            tracing::warn!("Failed to emit syntax-tokens: {e}");
        }
    });

    Ok(())
}
