mod commands;
mod document;
mod error;
mod remote;
mod search;
mod state;
mod syntax;

use std::time::Duration;

use tauri::{Emitter, Manager};
use tracing_subscriber::EnvFilter;

pub use error::{AppError, AppResult};

/// Payload emitted when a swap file is written.
#[derive(Debug, Clone, serde::Serialize)]
struct SwapWrittenPayload {
    path: String,
    swap_path: String,
}

#[cfg_attr(mobile, tauri::mobile_entry_point)]
pub fn run() {
    // Initialize tracing
    tracing_subscriber::fmt()
        .with_env_filter(
            EnvFilter::try_from_default_env().unwrap_or_else(|_| EnvFilter::new("info")),
        )
        .init();

    tracing::info!("Starting Ultimate Editor");

    tauri::Builder::default()
        .plugin(tauri_plugin_dialog::init())
        .plugin(tauri_plugin_fs::init())
        .manage(state::AppState::new())
        .invoke_handler(tauri::generate_handler![
            // File
            commands::file::open_file,
            commands::file::save_file,
            commands::file::list_directory,
            // Edit
            commands::edit::apply_edits,
            commands::edit::undo,
            commands::edit::redo,
            // Viewport
            commands::viewport::get_viewport,
            commands::viewport::get_line_count,
            commands::viewport::goto_line,
            // Search
            commands::search::search_file,
            commands::search::cancel_search,
            commands::search::replace_all,
            // Syntax
            commands::syntax::request_syntax_tokens,
            // Remote
            commands::remote::remote_connect,
            commands::remote::remote_disconnect,
            commands::remote::remote_list_directory,
            commands::remote::remote_open_file,
            commands::remote::remote_save_file,
            commands::remote::list_saved_connections,
            // Performance
            commands::perf::get_perf_metrics,
            // Window
            commands::window::create_window,
            // Swap
            commands::swap::get_swap_files,
            commands::swap::recover_swap_file,
            commands::swap::discard_swap_file,
            // Settings
            commands::settings::save_settings,
            commands::settings::load_settings,
        ])
        .setup(|app| {
            // Start the swap file auto-save timer.
            let handle = app.handle().clone();
            tauri::async_runtime::spawn(async move {
                swap_timer_loop(handle).await;
            });
            Ok(())
        })
        .run(tauri::generate_context!())
        .expect("error while running tauri application");
}

/// Background task that periodically writes swap files for dirty documents.
async fn swap_timer_loop(app: tauri::AppHandle) {
    let mut interval = tokio::time::interval(Duration::from_secs(30));

    loop {
        interval.tick().await;

        let state = app.state::<state::AppState>();
        let swap_dir = state.swap_dir.clone();

        // Collect dirty documents (clone rope for O(1) snapshot).
        let dirty_docs: Vec<(std::path::PathBuf, String, ropey::Rope)> = {
            let docs = match state.documents.lock() {
                Ok(d) => d,
                Err(_) => continue,
            };
            docs.iter()
                .filter(|(_, doc)| doc.dirty)
                .map(|(key, doc)| {
                    (key.clone(), doc.encoding.clone(), doc.buffer.rope().clone())
                })
                .collect()
        };

        if dirty_docs.is_empty() {
            continue;
        }

        // Write swap files (outside the lock).
        for (path, encoding, rope) in &dirty_docs {
            let content = rope.to_string();
            match document::swap::write_swap(&swap_dir, path, &content, encoding) {
                Ok(swap_path) => {
                    tracing::debug!("Swap written for {}", path.display());
                    let _ = app.emit(
                        "swap-written",
                        &SwapWrittenPayload {
                            path: path.to_string_lossy().to_string(),
                            swap_path: swap_path.to_string_lossy().to_string(),
                        },
                    );
                }
                Err(e) => {
                    tracing::warn!("Failed to write swap for {}: {e}", path.display());
                }
            }
        }

        // Mark documents as no longer dirty (for swap purposes).
        {
            let mut docs = match state.documents.lock() {
                Ok(d) => d,
                Err(_) => continue,
            };
            for (path, _, _) in &dirty_docs {
                if let Some(doc) = docs.get_mut(path) {
                    doc.dirty = false;
                }
            }
        }
    }
}
