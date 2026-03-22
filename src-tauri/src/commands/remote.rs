use std::path::PathBuf;

use serde::Serialize;
use tauri::{AppHandle, Emitter, Manager, State};

use crate::commands::file::{INITIAL_VIEWPORT_LINES, LARGE_FILE_THRESHOLD};
use crate::document::{self, DocumentBuffer};
use crate::error::{AppError, AppResult};
use crate::remote::provider::{AuthMethod, ConnectionConfig, RemoteDirEntry, SavedConnection};
use crate::remote::sftp::SftpConnection;
use crate::state::{AppState, DocumentState, FileMode};

// ── Response types ──────────────────────────────────────────────────────

#[derive(Debug, Serialize)]
pub struct ConnectResponse {
    pub connection_id: String,
    pub success: bool,
}

#[derive(Debug, Serialize)]
pub struct DisconnectResponse {
    pub success: bool,
}

#[derive(Debug, Serialize)]
pub struct RemoteListDirResponse {
    pub entries: Vec<RemoteDirEntry>,
}

#[derive(Debug, Serialize)]
pub struct RemoteOpenFileResponse {
    pub content: String,
    pub language: String,
    pub encoding: String,
    pub file_size: u64,
    pub line_count: usize,
    pub mode: String,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub viewport_start: Option<usize>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub viewport_end: Option<usize>,
    pub is_remote: bool,
    pub connection_id: String,
}

#[derive(Debug, Serialize)]
pub struct RemoteSaveResponse {
    pub success: bool,
}

#[derive(Debug, Serialize)]
pub struct SavedConnectionsResponse {
    pub connections: Vec<SavedConnection>,
}

#[derive(Debug, Clone, Serialize)]
pub struct RemoteStatusPayload {
    pub connection_id: String,
    pub status: String,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub message: Option<String>,
}

// ── Commands ────────────────────────────────────────────────────────────

/// Establish an SSH/SFTP connection.
#[tauri::command]
pub async fn remote_connect(
    host: String,
    port: u16,
    username: String,
    auth: AuthMethod,
    app: AppHandle,
    state: State<'_, AppState>,
) -> AppResult<ConnectResponse> {
    let connection_id = uuid::Uuid::new_v4().to_string();

    let config = ConnectionConfig {
        host: host.clone(),
        port,
        username: username.clone(),
        auth,
    };

    let conn = SftpConnection::connect(config).await?;

    // Store connection.
    {
        let mut conns = state.remote_connections.lock().await;
        conns.insert(connection_id.clone(), conn);
    }

    // Emit connected status.
    let _ = app.emit(
        "remote-status",
        &RemoteStatusPayload {
            connection_id: connection_id.clone(),
            status: "connected".to_string(),
            message: None,
        },
    );

    // Persist connection info (without secrets).
    save_connection_info(&app, &host, port, &username);

    Ok(ConnectResponse {
        connection_id,
        success: true,
    })
}

/// Disconnect an SSH/SFTP connection.
#[tauri::command]
pub async fn remote_disconnect(
    connection_id: String,
    app: AppHandle,
    state: State<'_, AppState>,
) -> AppResult<DisconnectResponse> {
    let conn = {
        let mut conns = state.remote_connections.lock().await;
        conns.remove(&connection_id)
    };

    if let Some(conn) = conn {
        if let Err(e) = conn.disconnect().await {
            tracing::warn!("Disconnect error: {e}");
        }
    }

    let _ = app.emit(
        "remote-status",
        &RemoteStatusPayload {
            connection_id,
            status: "disconnected".to_string(),
            message: None,
        },
    );

    Ok(DisconnectResponse { success: true })
}

/// List a remote directory via SFTP.
#[tauri::command]
pub async fn remote_list_directory(
    connection_id: String,
    path: String,
    state: State<'_, AppState>,
) -> AppResult<RemoteListDirResponse> {
    let conns = state.remote_connections.lock().await;
    let conn = conns
        .get(&connection_id)
        .ok_or_else(|| AppError::Other(format!("Connection not found: {connection_id}")))?;

    let entries = conn.list_dir(&path).await?;

    Ok(RemoteListDirResponse { entries })
}

/// Download a remote file into the local cache, then open it like a local file.
#[tauri::command]
pub async fn remote_open_file(
    connection_id: String,
    remote_path: String,
    state: State<'_, AppState>,
) -> AppResult<RemoteOpenFileResponse> {
    // 1. Stat the remote file.
    let (data, file_size) = {
        let conns = state.remote_connections.lock().await;
        let conn = conns
            .get(&connection_id)
            .ok_or_else(|| AppError::Other(format!("Connection not found: {connection_id}")))?;

        let stat = conn.stat(&remote_path).await?;
        let data = conn.read_file(&remote_path).await?;
        (data, stat.size)
    };

    // 2. Cache locally.
    let local_path = {
        let mut cache = state
            .remote_cache
            .lock()
            .map_err(|e| AppError::Other(format!("Cache lock poisoned: {e}")))?;
        cache.put(&connection_id, &remote_path, &data, 0, file_size)?
    };

    // 3. Load using existing document loading logic.
    let loaded = document::load_file(&local_path)?;
    let language = document::loader::detect_language(
        &PathBuf::from(&remote_path), // use remote path for extension detection
    );
    let buffer = DocumentBuffer::from_str(&loaded.content);
    let line_count = buffer.line_count();

    let is_large = file_size >= LARGE_FILE_THRESHOLD;

    let (response_content, viewport_start, viewport_end) = if is_large {
        let vp_end = INITIAL_VIEWPORT_LINES.min(line_count);
        let vp_content = buffer.get_lines_text(0, vp_end)?;
        (vp_content, Some(0usize), Some(vp_end))
    } else {
        (loaded.content, None, None)
    };

    // 4. Register in document state (keyed by local cache path).
    {
        let mut docs = state
            .documents
            .lock()
            .map_err(|e| AppError::Other(format!("Lock poisoned: {e}")))?;
        docs.insert(
            local_path,
            DocumentState {
                buffer,
                encoding: loaded.encoding.to_string(),
                path: PathBuf::from(&remote_path),
                mode: if is_large {
                    FileMode::Large
                } else {
                    FileMode::Standard
                },
                parse_version: 0,
                dirty: false,
            },
        );
    }

    Ok(RemoteOpenFileResponse {
        content: response_content,
        language: language.to_string(),
        encoding: loaded.encoding.to_string(),
        file_size,
        line_count,
        mode: if is_large { "large" } else { "standard" }.to_string(),
        viewport_start,
        viewport_end,
        is_remote: true,
        connection_id,
    })
}

/// Upload a local cache file to the remote server.
#[tauri::command]
pub async fn remote_save_file(
    connection_id: String,
    remote_path: String,
    local_cache_path: String,
    state: State<'_, AppState>,
) -> AppResult<RemoteSaveResponse> {
    let data = std::fs::read(&local_cache_path)
        .map_err(|e| AppError::Other(format!("Failed to read cache file: {e}")))?;

    let conns = state.remote_connections.lock().await;
    let conn = conns
        .get(&connection_id)
        .ok_or_else(|| AppError::Other(format!("Connection not found: {connection_id}")))?;

    conn.write_file(&remote_path, &data).await?;

    Ok(RemoteSaveResponse { success: true })
}

/// List saved connection configurations (no secrets).
#[tauri::command]
pub fn list_saved_connections() -> AppResult<SavedConnectionsResponse> {
    let connections = load_saved_connections();
    Ok(SavedConnectionsResponse { connections })
}

// ── Persistence helpers ─────────────────────────────────────────────────

fn connections_file_path() -> PathBuf {
    dirs::data_dir()
        .unwrap_or_else(|| PathBuf::from("."))
        .join("ultimate-editor")
        .join("remote-connections.json")
}

fn save_connection_info(app: &AppHandle, host: &str, port: u16, username: &str) {
    let path = match app.path().app_data_dir() {
        Ok(p) => p.join("remote-connections.json"),
        Err(_) => connections_file_path(),
    };

    let mut connections = load_saved_connections_from(&path);

    // Avoid duplicates.
    let exists = connections
        .iter()
        .any(|c| c.host == host && c.port == port && c.username == username);

    if !exists {
        connections.push(SavedConnection {
            host: host.to_string(),
            port,
            username: username.to_string(),
            name: format!("{username}@{host}"),
        });

        if let Some(parent) = path.parent() {
            std::fs::create_dir_all(parent).ok();
        }
        if let Ok(json) = serde_json::to_string_pretty(&connections) {
            std::fs::write(&path, json).ok();
        }
    }
}

fn load_saved_connections() -> Vec<SavedConnection> {
    load_saved_connections_from(&connections_file_path())
}

fn load_saved_connections_from(path: &PathBuf) -> Vec<SavedConnection> {
    match std::fs::read_to_string(path) {
        Ok(data) => serde_json::from_str(&data).unwrap_or_default(),
        Err(_) => Vec::new(),
    }
}
