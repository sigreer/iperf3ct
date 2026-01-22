use std::net::SocketAddr;

use tokio::net::TcpListener;
use tracing_subscriber::{layer::SubscriberExt, util::SubscriberInitExt};

use iperf3ct::{
    api::{create_router, handlers::auth::ensure_admin_user, handlers::presets::seed_default_presets},
    config::Config,
    db,
    encryption::Encryption,
    AppState,
};

#[tokio::main]
async fn main() -> anyhow::Result<()> {
    // Load .env file
    dotenvy::dotenv().ok();

    // Load configuration
    let config = Config::from_env()?;

    // Initialize tracing
    tracing_subscriber::registry()
        .with(
            tracing_subscriber::EnvFilter::try_from_default_env()
                .unwrap_or_else(|_| config.rust_log.clone().into()),
        )
        .with(tracing_subscriber::fmt::layer())
        .init();

    tracing::info!("Starting iperf3ct server");

    // Connect to database
    let db = db::connect(&config.database_url).await?;

    // Initialize encryption
    let encryption = Encryption::new(&config.encryption_key)?;

    // Create app state
    let state = AppState {
        db,
        config: config.clone(),
        encryption,
    };

    // Ensure admin user exists
    if let Err(e) = ensure_admin_user(&state).await {
        tracing::warn!("Failed to create admin user: {}", e);
    }

    // Seed default presets
    if let Err(e) = seed_default_presets(&state).await {
        tracing::warn!("Failed to seed default presets: {}", e);
    }

    // Create router
    let app = create_router(state);

    // Start server
    let addr: SocketAddr = config.server_addr().parse()?;
    tracing::info!("Listening on {}", addr);

    let listener = TcpListener::bind(addr).await?;
    axum::serve(listener, app).await?;

    Ok(())
}
