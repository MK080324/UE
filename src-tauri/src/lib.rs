mod commands;
mod document;
mod error;
mod remote;
mod search;
mod state;
mod syntax;

use tracing_subscriber::EnvFilter;

pub use error::{AppError, AppResult};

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
            commands::file::open_file,
            commands::file::save_file,
            commands::file::list_directory,
            commands::edit::apply_edits,
            commands::edit::undo,
            commands::edit::redo,
            commands::viewport::get_viewport,
            commands::viewport::get_line_count,
            commands::viewport::goto_line,
            commands::search::search_file,
            commands::search::cancel_search,
            commands::search::replace_all,
            commands::syntax::request_syntax_tokens,
            commands::remote::remote_connect,
            commands::remote::remote_disconnect,
            commands::remote::remote_list_directory,
            commands::remote::remote_open_file,
            commands::remote::remote_save_file,
            commands::remote::list_saved_connections,
            commands::perf::get_perf_metrics,
        ])
        .run(tauri::generate_context!())
        .expect("error while running tauri application");
}
