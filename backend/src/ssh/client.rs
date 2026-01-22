use std::sync::Arc;
use russh::*;
use russh::keys::*;

use crate::error::{AppError, Result};
use crate::models::AuthType;

pub struct SshClient {
    session: client::Handle<ClientHandler>,
}

struct ClientHandler;

impl client::Handler for ClientHandler {
    type Error = russh::Error;

    async fn check_server_key(
        &mut self,
        _server_public_key: &PublicKey,
    ) -> core::result::Result<bool, Self::Error> {
        // Accept all server keys (similar to StrictHostKeyChecking=no)
        // In production, you might want to verify against known_hosts
        Ok(true)
    }
}

impl SshClient {
    pub async fn connect(
        hostname: &str,
        port: u16,
        username: &str,
        auth_type: &AuthType,
        credentials: &str,
    ) -> Result<Self> {
        let config = client::Config {
            inactivity_timeout: Some(std::time::Duration::from_secs(300)),
            ..<_>::default()
        };
        let config = Arc::new(config);
        let handler = ClientHandler;

        let addr = format!("{}:{}", hostname, port);

        let mut session = client::connect(config, &addr[..], handler)
            .await
            .map_err(|e| AppError::Ssh(format!("SSH connection failed to {}: {}", addr, e)))?;

        // Authenticate
        let auth_result = match auth_type {
            AuthType::Password => {
                session
                    .authenticate_password(username, credentials)
                    .await
                    .map_err(|e| AppError::Ssh(format!("Password authentication failed: {}", e)))?
            }
            AuthType::Key => {
                let key = russh::keys::decode_secret_key(credentials, None)
                    .map_err(|e| AppError::Ssh(format!("Failed to decode private key: {}", e)))?;
                let key_with_alg = PrivateKeyWithHashAlg::new(Arc::new(key), None);
                session
                    .authenticate_publickey(username, key_with_alg)
                    .await
                    .map_err(|e| AppError::Ssh(format!("Key authentication failed: {}", e)))?
            }
        };

        if !auth_result.success() {
            return Err(AppError::Ssh("Authentication failed".to_string()));
        }

        Ok(Self { session })
    }

    pub async fn execute(&mut self, command: &str) -> Result<CommandOutput> {
        let mut channel = self
            .session
            .channel_open_session()
            .await
            .map_err(|e| AppError::Ssh(format!("Failed to open channel: {}", e)))?;

        channel
            .exec(true, command)
            .await
            .map_err(|e| AppError::Ssh(format!("Failed to execute command: {}", e)))?;

        let mut stdout = Vec::new();
        let mut stderr = Vec::new();
        let mut exit_status = None;

        loop {
            match channel.wait().await {
                Some(ChannelMsg::Data { data }) => {
                    stdout.extend_from_slice(&data);
                }
                Some(ChannelMsg::ExtendedData { data, ext }) => {
                    if ext == 1 {
                        // stderr
                        stderr.extend_from_slice(&data);
                    }
                }
                Some(ChannelMsg::ExitStatus { exit_status: status }) => {
                    exit_status = Some(status);
                }
                Some(ChannelMsg::Eof) | None => break,
                _ => {}
            }
        }

        Ok(CommandOutput {
            stdout: String::from_utf8_lossy(&stdout).to_string(),
            stderr: String::from_utf8_lossy(&stderr).to_string(),
            exit_status: exit_status.unwrap_or(0),
        })
    }

    pub async fn execute_background(&mut self, command: &str) -> Result<()> {
        // Execute a command in the background (for starting iperf3 server)
        let bg_command = format!("nohup {} > /dev/null 2>&1 &", command);
        self.execute(&bg_command).await?;
        Ok(())
    }

    pub async fn close(self) -> Result<()> {
        self.session
            .disconnect(Disconnect::ByApplication, "", "")
            .await
            .map_err(|e| AppError::Ssh(format!("Failed to close connection: {}", e)))?;
        Ok(())
    }
}

#[derive(Debug)]
pub struct CommandOutput {
    pub stdout: String,
    pub stderr: String,
    pub exit_status: u32,
}
