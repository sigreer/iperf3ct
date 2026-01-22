use serde::{Deserialize, Serialize};
use uuid::Uuid;
use chrono::{DateTime, Utc};

// Auth types
#[derive(Debug, Serialize, Deserialize)]
pub struct LoginRequest {
    pub username: String,
    pub password: String,
}

#[derive(Debug, Serialize, Deserialize)]
pub struct LoginResponse {
    pub token: String,
    pub user: UserInfo,
}

#[derive(Debug, Serialize, Deserialize)]
pub struct UserInfo {
    pub id: Uuid,
    pub username: String,
}

#[derive(Debug, Serialize, Deserialize)]
pub struct Claims {
    pub sub: Uuid,
    pub username: String,
    pub exp: i64,
    pub iat: i64,
}

// Host types
#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum AuthType {
    Password,
    Key,
}

impl std::fmt::Display for AuthType {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            AuthType::Password => write!(f, "password"),
            AuthType::Key => write!(f, "key"),
        }
    }
}

impl std::str::FromStr for AuthType {
    type Err = String;

    fn from_str(s: &str) -> Result<Self, Self::Err> {
        match s.to_lowercase().as_str() {
            "password" => Ok(AuthType::Password),
            "key" => Ok(AuthType::Key),
            _ => Err(format!("Invalid auth type: {}", s)),
        }
    }
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum OsType {
    Linux,
    Windows,
}

impl std::fmt::Display for OsType {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            OsType::Linux => write!(f, "linux"),
            OsType::Windows => write!(f, "windows"),
        }
    }
}

impl std::str::FromStr for OsType {
    type Err = String;

    fn from_str(s: &str) -> Result<Self, Self::Err> {
        match s.to_lowercase().as_str() {
            "linux" => Ok(OsType::Linux),
            "windows" => Ok(OsType::Windows),
            _ => Err(format!("Invalid OS type: {}", s)),
        }
    }
}

#[derive(Debug, Serialize, Deserialize)]
pub struct CreateHostRequest {
    pub name: String,
    pub hostname: String,
    pub port: Option<i32>,
    pub username: String,
    pub auth_type: AuthType,
    pub credentials: String, // Password or private key content
    pub os_type: OsType,
}

#[derive(Debug, Serialize, Deserialize)]
pub struct UpdateHostRequest {
    pub name: Option<String>,
    pub hostname: Option<String>,
    pub port: Option<i32>,
    pub username: Option<String>,
    pub auth_type: Option<AuthType>,
    pub credentials: Option<String>,
    pub os_type: Option<OsType>,
}

#[derive(Debug, Serialize, Deserialize)]
pub struct HostResponse {
    pub id: Uuid,
    pub name: String,
    pub hostname: String,
    pub port: i32,
    pub username: String,
    pub auth_type: String,
    pub os_type: String,
    pub created_at: DateTime<Utc>,
    pub updated_at: DateTime<Utc>,
}

#[derive(Debug, Serialize, Deserialize)]
pub struct TestConnectionResponse {
    pub success: bool,
    pub message: String,
    pub latency_ms: Option<u64>,
}

// Test preset types
#[derive(Debug, Serialize, Deserialize)]
pub struct CreatePresetRequest {
    pub name: String,
    pub description: Option<String>,
    pub iperf_args: serde_json::Value,
}

#[derive(Debug, Serialize, Deserialize)]
pub struct UpdatePresetRequest {
    pub name: Option<String>,
    pub description: Option<String>,
    pub iperf_args: Option<serde_json::Value>,
}

#[derive(Debug, Serialize, Deserialize)]
pub struct PresetResponse {
    pub id: Uuid,
    pub name: String,
    pub description: Option<String>,
    pub iperf_args: serde_json::Value,
    pub created_at: DateTime<Utc>,
}

// Test run types
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
#[serde(rename_all = "lowercase")]
pub enum TestStatus {
    Pending,
    Running,
    Completed,
    Failed,
    Cancelled,
}

impl std::fmt::Display for TestStatus {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            TestStatus::Pending => write!(f, "pending"),
            TestStatus::Running => write!(f, "running"),
            TestStatus::Completed => write!(f, "completed"),
            TestStatus::Failed => write!(f, "failed"),
            TestStatus::Cancelled => write!(f, "cancelled"),
        }
    }
}

impl std::str::FromStr for TestStatus {
    type Err = String;

    fn from_str(s: &str) -> Result<Self, Self::Err> {
        match s.to_lowercase().as_str() {
            "pending" => Ok(TestStatus::Pending),
            "running" => Ok(TestStatus::Running),
            "completed" => Ok(TestStatus::Completed),
            "failed" => Ok(TestStatus::Failed),
            "cancelled" => Ok(TestStatus::Cancelled),
            _ => Err(format!("Invalid test status: {}", s)),
        }
    }
}

#[derive(Debug, Serialize, Deserialize)]
pub struct CreateTestRequest {
    pub client_host_id: Uuid,
    pub server_host_id: Uuid,
    pub preset_id: Option<Uuid>,
    pub custom_args: Option<serde_json::Value>,
}

#[derive(Debug, Serialize, Deserialize)]
pub struct TestRunResponse {
    pub id: Uuid,
    pub client_host_id: Uuid,
    pub server_host_id: Uuid,
    pub preset_id: Option<Uuid>,
    pub custom_args: Option<serde_json::Value>,
    pub status: String,
    pub started_at: Option<DateTime<Utc>>,
    pub completed_at: Option<DateTime<Utc>>,
    pub created_at: DateTime<Utc>,
}

#[derive(Debug, Serialize, Deserialize)]
pub struct TestResultResponse {
    pub id: Uuid,
    pub test_run_id: Uuid,
    pub raw_json: serde_json::Value,
    pub summary: serde_json::Value,
    pub created_at: DateTime<Utc>,
}

// iperf3 JSON output structures
#[derive(Debug, Serialize, Deserialize)]
pub struct Iperf3Result {
    pub start: Iperf3Start,
    pub intervals: Vec<Iperf3Interval>,
    pub end: Iperf3End,
}

#[derive(Debug, Serialize, Deserialize)]
pub struct Iperf3Start {
    pub connected: Vec<Iperf3Connection>,
    pub version: String,
    pub system_info: String,
    pub timestamp: Iperf3Timestamp,
    pub test_start: Iperf3TestStart,
}

#[derive(Debug, Serialize, Deserialize)]
pub struct Iperf3Connection {
    pub socket: i32,
    pub local_host: String,
    pub local_port: i32,
    pub remote_host: String,
    pub remote_port: i32,
}

#[derive(Debug, Serialize, Deserialize)]
pub struct Iperf3Timestamp {
    pub time: String,
    pub timesecs: i64,
}

#[derive(Debug, Serialize, Deserialize)]
pub struct Iperf3TestStart {
    pub protocol: String,
    pub num_streams: i32,
    pub blksize: i64,
    pub duration: i32,
}

#[derive(Debug, Serialize, Deserialize)]
pub struct Iperf3Interval {
    pub streams: Vec<Iperf3Stream>,
    pub sum: Iperf3Sum,
}

#[derive(Debug, Serialize, Deserialize)]
pub struct Iperf3Stream {
    pub socket: i32,
    pub start: f64,
    pub end: f64,
    pub seconds: f64,
    pub bytes: i64,
    pub bits_per_second: f64,
    #[serde(default)]
    pub retransmits: Option<i32>,
    #[serde(default)]
    pub snd_cwnd: Option<i64>,
    #[serde(default)]
    pub rtt: Option<i64>,
    #[serde(default)]
    pub rttvar: Option<i64>,
    #[serde(default)]
    pub pmtu: Option<i32>,
}

#[derive(Debug, Serialize, Deserialize)]
pub struct Iperf3Sum {
    pub start: f64,
    pub end: f64,
    pub seconds: f64,
    pub bytes: i64,
    pub bits_per_second: f64,
    #[serde(default)]
    pub retransmits: Option<i32>,
}

#[derive(Debug, Serialize, Deserialize)]
pub struct Iperf3End {
    pub streams: Vec<Iperf3EndStream>,
    pub sum_sent: Iperf3SumSent,
    pub sum_received: Iperf3SumReceived,
    pub cpu_utilization_percent: Iperf3CpuUtilization,
}

#[derive(Debug, Serialize, Deserialize)]
pub struct Iperf3EndStream {
    pub sender: Iperf3StreamSummary,
    pub receiver: Iperf3StreamSummary,
}

#[derive(Debug, Serialize, Deserialize)]
pub struct Iperf3StreamSummary {
    pub socket: i32,
    pub start: f64,
    pub end: f64,
    pub seconds: f64,
    pub bytes: i64,
    pub bits_per_second: f64,
    #[serde(default)]
    pub retransmits: Option<i32>,
    #[serde(default)]
    pub max_snd_cwnd: Option<i64>,
    #[serde(default)]
    pub max_rtt: Option<i64>,
    #[serde(default)]
    pub min_rtt: Option<i64>,
    #[serde(default)]
    pub mean_rtt: Option<i64>,
}

#[derive(Debug, Serialize, Deserialize)]
pub struct Iperf3SumSent {
    pub start: f64,
    pub end: f64,
    pub seconds: f64,
    pub bytes: i64,
    pub bits_per_second: f64,
    #[serde(default)]
    pub retransmits: Option<i32>,
}

#[derive(Debug, Serialize, Deserialize)]
pub struct Iperf3SumReceived {
    pub start: f64,
    pub end: f64,
    pub seconds: f64,
    pub bytes: i64,
    pub bits_per_second: f64,
}

#[derive(Debug, Serialize, Deserialize)]
pub struct Iperf3CpuUtilization {
    pub host_total: f64,
    pub host_user: f64,
    pub host_system: f64,
    pub remote_total: f64,
    pub remote_user: f64,
    pub remote_system: f64,
}

// Test result summary (extracted key metrics)
#[derive(Debug, Serialize, Deserialize)]
pub struct TestSummary {
    pub protocol: String,
    pub duration_seconds: f64,
    pub bytes_sent: i64,
    pub bytes_received: i64,
    pub bits_per_second_sent: f64,
    pub bits_per_second_received: f64,
    pub retransmits: Option<i32>,
    pub cpu_host: f64,
    pub cpu_remote: f64,
}

// Query parameters
#[derive(Debug, Deserialize)]
pub struct ResultsQuery {
    pub host_id: Option<Uuid>,
    pub preset_id: Option<Uuid>,
    pub status: Option<String>,
    pub from: Option<DateTime<Utc>>,
    pub to: Option<DateTime<Utc>>,
    pub limit: Option<i64>,
    pub offset: Option<i64>,
}

#[derive(Debug, Deserialize)]
pub struct CompareQuery {
    pub test_ids: String, // Comma-separated UUIDs
}
