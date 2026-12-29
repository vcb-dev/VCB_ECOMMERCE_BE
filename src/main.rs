use migration::{Migrator, MigratorTrait};
use std::sync::Arc;
use tokio::net::TcpListener;
use tracing::info;
use vcbecom_be::config::AppConfig;
use vcbecom_be::create_app;
use vcbecom_be::db;
use vcbecom_be::seed;
use vcbecom_be::state::AppState;

/**
 * Main function của app
 */
#[tokio::main]
async fn main() -> anyhow::Result<()> {
    dotenvy::dotenv().ok();
    tracing_subscriber::fmt()
        .with_env_filter(
            tracing_subscriber::EnvFilter::try_from_default_env()
                .unwrap_or_else(|_| tracing_subscriber::EnvFilter::new("info")),
        )
        .init();

    let config = AppConfig::from_env()?;
    info!("postgres schema {}", config.database_schema);
    let db = db::connect(&config).await?;
    Migrator::up(&db, None).await?;

    let r2 = vcbecom_be::media::client::client(&config.r2);
    let state = AppState {
        db,
        config: Arc::new(config),
        r2,
    };
    seed::run(&state).await?;

    let port = state.config.port;
    let app = create_app(state);
    let listener = TcpListener::bind(("0.0.0.0", port)).await?;
    info!("listening on {port}");
    axum::serve(listener, app)
        .with_graceful_shutdown(shutdown_signal())
        .await?;
    Ok(())
}

/**
 * Function để shutdown signal tức là khi người dùng nhấn Ctrl+C để shutdown app
 */
async fn shutdown_signal() {
    let _ = tokio::signal::ctrl_c().await;
}
