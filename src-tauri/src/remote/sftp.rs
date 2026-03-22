use std::sync::Arc;

use russh::client;
use russh::keys::{key::PrivateKeyWithHashAlg, PrivateKey, PublicKey};
use russh_sftp::client::SftpSession;
use tokio::sync::Mutex;

use crate::error::{AppError, AppResult};
use crate::remote::provider::{AuthMethod, ConnectionConfig, RemoteDirEntry, RemoteFileStat};

/// Minimal russh client handler — accepts all server host keys.
struct ClientHandler;

impl client::Handler for ClientHandler {
    type Error = russh::Error;

    fn check_server_key(
        &mut self,
        _server_public_key: &PublicKey,
    ) -> impl std::future::Future<Output = Result<bool, Self::Error>> + Send {
        // MVP: accept all host keys.
        std::future::ready(Ok(true))
    }
}

/// An active SFTP connection.
pub struct SftpConnection {
    /// The SSH session handle (for keepalive / reconnect).
    handle: client::Handle<ClientHandler>,
    /// The SFTP session for file operations.
    sftp: Mutex<SftpSession>,
    /// Saved config for reconnection.
    #[allow(dead_code)]
    pub config: ConnectionConfig,
}

impl SftpConnection {
    /// Establish a new SSH + SFTP connection.
    pub async fn connect(config: ConnectionConfig) -> AppResult<Self> {
        let ssh_config = Arc::new(client::Config {
            // Send keepalive every 15 seconds.
            keepalive_interval: Some(std::time::Duration::from_secs(15)),
            keepalive_max: 3,
            ..Default::default()
        });

        let handler = ClientHandler;
        let mut handle = client::connect(
            ssh_config,
            (config.host.as_str(), config.port),
            handler,
        )
        .await
        .map_err(|e| AppError::Other(format!("SSH connect failed: {e}")))?;

        // Authenticate.
        match &config.auth {
            AuthMethod::Password { password } => {
                let result = handle
                    .authenticate_password(&config.username, password)
                    .await
                    .map_err(|e| AppError::Other(format!("SSH auth failed: {e}")))?;
                if !matches!(result, russh::client::AuthResult::Success) {
                    return Err(AppError::Other("Password authentication rejected".into()));
                }
            }
            AuthMethod::Key { key_path } => {
                let key: PrivateKey = russh::keys::load_secret_key(key_path, None)
                    .map_err(|e| AppError::Other(format!("Failed to load SSH key: {e}")))?;
                let key_with_alg = PrivateKeyWithHashAlg::new(Arc::new(key), None);
                let result = handle
                    .authenticate_publickey(&config.username, key_with_alg)
                    .await
                    .map_err(|e| AppError::Other(format!("SSH key auth failed: {e}")))?;
                if !matches!(result, russh::client::AuthResult::Success) {
                    return Err(AppError::Other("Public key authentication rejected".into()));
                }
            }
        }

        // Open SFTP subsystem.
        let channel = handle
            .channel_open_session()
            .await
            .map_err(|e| AppError::Other(format!("Failed to open SSH channel: {e}")))?;

        channel
            .request_subsystem(true, "sftp")
            .await
            .map_err(|e| AppError::Other(format!("Failed to request SFTP subsystem: {e}")))?;

        let sftp = SftpSession::new(channel.into_stream())
            .await
            .map_err(|e| AppError::Other(format!("Failed to init SFTP session: {e}")))?;

        tracing::info!("SFTP connected to {}:{}", config.host, config.port);

        Ok(Self {
            handle,
            sftp: Mutex::new(sftp),
            config,
        })
    }

    /// List directory entries at the given remote path.
    pub async fn list_dir(&self, path: &str) -> AppResult<Vec<RemoteDirEntry>> {
        let sftp = self.sftp.lock().await;

        let dir_entries = sftp
            .read_dir(path)
            .await
            .map_err(|e| AppError::Other(format!("SFTP readdir failed: {e}")))?;

        let mut entries = Vec::new();
        for entry in dir_entries {
            let name = entry.file_name();
            if name == "." || name == ".." {
                continue;
            }

            let full_path = if path.ends_with('/') {
                format!("{path}{name}")
            } else {
                format!("{path}/{name}")
            };

            let is_dir = entry.file_type().is_dir();
            let size = if is_dir {
                None
            } else {
                Some(entry.metadata().len())
            };

            entries.push(RemoteDirEntry {
                name,
                path: full_path,
                is_dir,
                size,
            });
        }

        // Sort: directories first, then alphabetical.
        entries.sort_by(|a, b| {
            b.is_dir
                .cmp(&a.is_dir)
                .then_with(|| a.name.to_lowercase().cmp(&b.name.to_lowercase()))
        });

        Ok(entries)
    }

    /// Read the entire contents of a remote file.
    pub async fn read_file(&self, path: &str) -> AppResult<Vec<u8>> {
        let sftp = self.sftp.lock().await;

        let data = sftp
            .read(path)
            .await
            .map_err(|e| AppError::Other(format!("SFTP read failed: {e}")))?;

        Ok(data)
    }

    /// Write data to a remote file (full overwrite).
    pub async fn write_file(&self, path: &str, data: &[u8]) -> AppResult<()> {
        let sftp = self.sftp.lock().await;

        sftp.write(path, data)
            .await
            .map_err(|e| AppError::Other(format!("SFTP write failed: {e}")))?;

        Ok(())
    }

    /// Get file metadata (size, mtime).
    pub async fn stat(&self, path: &str) -> AppResult<RemoteFileStat> {
        let sftp = self.sftp.lock().await;

        let attrs = sftp
            .metadata(path)
            .await
            .map_err(|e| AppError::Other(format!("SFTP stat failed: {e}")))?;

        Ok(RemoteFileStat {
            size: attrs.len(),
            mtime: attrs.mtime.unwrap_or(0) as u64,
        })
    }

    /// Disconnect the SSH session.
    pub async fn disconnect(self) -> AppResult<()> {
        self.handle
            .disconnect(russh::Disconnect::ByApplication, "User disconnect", "")
            .await
            .map_err(|e| AppError::Other(format!("SSH disconnect failed: {e}")))?;
        Ok(())
    }
}
