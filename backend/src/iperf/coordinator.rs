use tokio::time::{sleep, Duration};

use crate::error::{AppError, Result};
use crate::models::AuthType;
use crate::ssh::SshClient;

use super::presets::build_iperf_args;

const IPERF3_SERVER_PORT: u16 = 5201;
const SERVER_STARTUP_DELAY_MS: u64 = 1000;

pub struct TestCoordinator;

impl TestCoordinator {
    pub fn new() -> Self {
        Self
    }

    pub async fn execute(
        &self,
        // Server host connection details
        server_hostname: &str,
        server_ssh_port: u16,
        server_username: &str,
        server_auth_type: &AuthType,
        server_credentials: &str,
        // Client host connection details
        client_hostname: &str,
        client_ssh_port: u16,
        client_username: &str,
        client_auth_type: &AuthType,
        client_credentials: &str,
        // Test configuration
        iperf_args: &serde_json::Value,
    ) -> Result<serde_json::Value> {
        tracing::info!(
            "Starting iperf3 test: client={} -> server={}",
            client_hostname,
            server_hostname
        );

        // Connect to server host
        let mut server_ssh = SshClient::connect(
            server_hostname,
            server_ssh_port,
            server_username,
            server_auth_type,
            server_credentials,
        )
        .await
        .map_err(|e| AppError::TestExecution(format!("Failed to connect to server host: {}", e)))?;

        // Get the iperf3 port from args or use default
        let iperf_port = iperf_args
            .get("port")
            .and_then(|v| v.as_i64())
            .unwrap_or(IPERF3_SERVER_PORT as i64) as u16;

        // Kill any existing iperf3 server on this port
        let kill_cmd = format!("pkill -f 'iperf3.*-s.*-p {}' || true", iperf_port);
        let _ = server_ssh.execute(&kill_cmd).await;

        // Start iperf3 server
        let server_cmd = format!("iperf3 -s -p {} -1", iperf_port); // -1 for single client mode
        tracing::debug!("Starting iperf3 server: {}", server_cmd);

        server_ssh
            .execute_background(&server_cmd)
            .await
            .map_err(|e| AppError::TestExecution(format!("Failed to start iperf3 server: {}", e)))?;

        // Wait for server to start
        sleep(Duration::from_millis(SERVER_STARTUP_DELAY_MS)).await;

        // Connect to client host
        let mut client_ssh = SshClient::connect(
            client_hostname,
            client_ssh_port,
            client_username,
            client_auth_type,
            client_credentials,
        )
        .await
        .map_err(|e| AppError::TestExecution(format!("Failed to connect to client host: {}", e)))?;

        // Build and execute iperf3 client command
        let client_args = build_iperf_args(iperf_args, server_hostname);
        let client_cmd = format!("iperf3 {} -p {}", client_args, iperf_port);
        tracing::debug!("Running iperf3 client: {}", client_cmd);

        let output = client_ssh
            .execute(&client_cmd)
            .await
            .map_err(|e| AppError::TestExecution(format!("Failed to run iperf3 client: {}", e)))?;

        // Clean up connections
        let _ = server_ssh.close().await;
        let _ = client_ssh.close().await;

        // Check for errors
        if output.exit_status != 0 {
            let error_msg = if !output.stderr.is_empty() {
                output.stderr
            } else {
                output.stdout
            };
            return Err(AppError::TestExecution(format!(
                "iperf3 client failed (exit code {}): {}",
                output.exit_status, error_msg
            )));
        }

        // Parse JSON output
        let result: serde_json::Value = serde_json::from_str(&output.stdout).map_err(|e| {
            AppError::TestExecution(format!(
                "Failed to parse iperf3 output: {}. Raw output: {}",
                e, output.stdout
            ))
        })?;

        // Check for iperf3 error in JSON
        if let Some(error) = result.get("error") {
            return Err(AppError::TestExecution(format!(
                "iperf3 reported error: {}",
                error
            )));
        }

        tracing::info!("iperf3 test completed successfully");
        Ok(result)
    }
}

impl Default for TestCoordinator {
    fn default() -> Self {
        Self::new()
    }
}
