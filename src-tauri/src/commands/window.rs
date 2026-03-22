use serde::Serialize;
use tauri::{AppHandle, Emitter, WebviewUrl, WebviewWindowBuilder};

use crate::error::AppResult;

#[derive(Debug, Serialize)]
pub struct CreateWindowResponse {
    pub window_id: String,
}

#[derive(Debug, Clone, Serialize)]
struct OpenFileRequestPayload {
    pub path: String,
}

/// Create a new editor window.
///
/// If `file_path` is provided, the new window receives an `open-file-request`
/// event so the frontend knows which file to open.
#[tauri::command]
pub async fn create_window(
    file_path: Option<String>,
    app: AppHandle,
) -> AppResult<CreateWindowResponse> {
    let window_id = format!("ue-{}", uuid::Uuid::new_v4());

    let window = WebviewWindowBuilder::new(
        &app,
        &window_id,
        WebviewUrl::App("index.html".into()),
    )
    .title("Ultimate Editor")
    .inner_size(1200.0, 800.0)
    .build()?;

    // If a file path was specified, tell the new window to open it.
    if let Some(path) = file_path {
        let _ = window.emit("open-file-request", &OpenFileRequestPayload { path });
    }

    tracing::info!("Created new window: {window_id}");

    Ok(CreateWindowResponse { window_id })
}
