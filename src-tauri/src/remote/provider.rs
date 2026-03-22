use serde::{Deserialize, Serialize};

/// A directory entry from a remote file system.
#[derive(Debug, Clone, Serialize)]
pub struct RemoteDirEntry {
    pub name: String,
    pub path: String,
    pub is_dir: bool,
    pub size: Option<u64>,
}

/// Metadata for a remote file.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct RemoteFileStat {
    pub size: u64,
    /// Modification time as Unix timestamp (seconds).
    pub mtime: u64,
}

/// Authentication method for remote connections.
#[derive(Debug, Clone, Deserialize)]
#[serde(tag = "type")]
pub enum AuthMethod {
    #[serde(rename = "password")]
    Password { password: String },
    #[serde(rename = "key")]
    Key { key_path: String },
}

/// Configuration for a remote connection (stored for reconnection).
#[derive(Debug, Clone)]
pub struct ConnectionConfig {
    pub host: String,
    pub port: u16,
    pub username: String,
    pub auth: AuthMethod,
}

/// A saved connection entry (persisted to disk, no secrets).
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct SavedConnection {
    pub host: String,
    pub port: u16,
    pub username: String,
    pub name: String,
}
