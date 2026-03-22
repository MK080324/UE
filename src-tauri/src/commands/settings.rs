use std::path::PathBuf;

use serde::Serialize;
use tauri::{AppHandle, Manager};

use crate::error::AppResult;

#[derive(Debug, Serialize)]
pub struct SaveSettingsResponse {
    pub success: bool,
}

#[derive(Debug, Serialize)]
pub struct LoadSettingsResponse {
    pub settings: serde_json::Value,
}

/// Save user settings to app_data_dir/settings.json.
#[tauri::command]
pub fn save_settings(
    settings: serde_json::Value,
    app: AppHandle,
) -> AppResult<SaveSettingsResponse> {
    let path = settings_path(&app);

    if let Some(parent) = path.parent() {
        std::fs::create_dir_all(parent)?;
    }

    let json = serde_json::to_string_pretty(&settings)?;
    std::fs::write(&path, json)?;

    tracing::info!("Settings saved to {}", path.display());

    Ok(SaveSettingsResponse { success: true })
}

/// Load user settings from app_data_dir/settings.json.
#[tauri::command]
pub fn load_settings(app: AppHandle) -> AppResult<LoadSettingsResponse> {
    let path = settings_path(&app);

    let settings = if path.exists() {
        let data = std::fs::read_to_string(&path)?;
        serde_json::from_str(&data)?
    } else {
        default_settings()
    };

    Ok(LoadSettingsResponse { settings })
}

fn settings_path(app: &AppHandle) -> PathBuf {
    app.path()
        .app_data_dir()
        .unwrap_or_else(|_| {
            dirs::data_dir()
                .unwrap_or_else(std::env::temp_dir)
                .join("ultimate-editor")
        })
        .join("settings.json")
}

fn default_settings() -> serde_json::Value {
    serde_json::json!({
        "fontFamily": "Menlo, Monaco, 'Courier New', monospace",
        "fontSize": 14,
        "theme": "monokai",
        "tabWidth": 4,
        "autoSaveIntervalSecs": 30,
        "wordWrap": false,
        "lineNumbers": true,
        "minimap": true
    })
}
