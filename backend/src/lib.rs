pub mod api;
pub mod config;
pub mod db;
pub mod encryption;
pub mod error;
pub mod iperf;
pub mod models;
pub mod ssh;

use sea_orm::DatabaseConnection;

use config::Config;
use encryption::Encryption;

#[derive(Clone)]
pub struct AppState {
    pub db: DatabaseConnection,
    pub config: Config,
    pub encryption: Encryption,
}
