use std::{error::Error, net::SocketAddr};

use tokio::net::TcpListener;
use tracing::{info, warn};
use tracing_subscriber::EnvFilter;

use a205f_node::{
    app::{self, AppState},
    config::Config,
    db,
};

#[tokio::main(worker_threads = 2)]
async fn main() -> Result<(), Box<dyn Error + Send + Sync>> {
    dotenvy::dotenv().ok();
    let config = Config::from_env()?;
    init_tracing(&config.log_level, &config.log_format);

    tokio::fs::create_dir_all(&config.data_dir).await?;
    let pool = db::connect(&config.database_path).await?;
    let state = AppState::new(
        pool,
        config.api_key.clone(),
        config.data_dir.clone(),
        config.database_path.clone(),
    );

    let app = app::build_router(
        state,
        config.cors_origins.clone(),
        config.max_concurrent_requests,
        config.request_timeout_secs,
    );

    let listener = TcpListener::bind(config.bind).await?;
    let bound: SocketAddr = listener.local_addr()?;
    info!(
        address = %bound,
        database = %config.database_path.display(),
        version = env!("CARGO_PKG_VERSION"),
        "A205F Node is ready"
    );

    axum::serve(
        listener,
        app.into_make_service_with_connect_info::<SocketAddr>(),
    )
    .with_graceful_shutdown(shutdown_signal())
    .await?;

    info!("A205F Node stopped cleanly");
    Ok(())
}

fn init_tracing(level: &str, format: &str) {
    let filter = EnvFilter::try_from_default_env().unwrap_or_else(|_| EnvFilter::new(level));
    if format == "pretty" {
        tracing_subscriber::fmt()
            .with_env_filter(filter)
            .with_target(false)
            .compact()
            .init();
    } else {
        tracing_subscriber::fmt()
            .with_env_filter(filter)
            .with_target(true)
            .json()
            .init();
    }
}

async fn shutdown_signal() {
    let ctrl_c = async {
        if let Err(error) = tokio::signal::ctrl_c().await {
            warn!(%error, "failed to install Ctrl-C handler");
        }
    };

    #[cfg(unix)]
    let terminate = async {
        match tokio::signal::unix::signal(tokio::signal::unix::SignalKind::terminate()) {
            Ok(mut signal) => {
                signal.recv().await;
            }
            Err(error) => warn!(%error, "failed to install SIGTERM handler"),
        }
    };

    #[cfg(not(unix))]
    let terminate = std::future::pending::<()>();

    tokio::select! {
        _ = ctrl_c => {},
        _ = terminate => {},
    }

    info!("shutdown signal received");
}
