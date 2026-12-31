use crate::{app, config::AppConfig, state::AppState};
use anyhow::{Context, Result};
use tracing_subscriber::{EnvFilter, layer::SubscriberExt, util::SubscriberInitExt};

pub async fn run_api() -> Result<()> {
    let _ = dotenvy::dotenv();
    init_tracing();
    let config = AppConfig::load()?;
    let state = AppState::connect(config.clone()).await?;
    let app = app::build_app(state).await;
    let listener = tokio::net::TcpListener::bind(config.socket_addr()?)
        .await
        .context("bind API listener")?;
    tracing::info!(service = %config.service_name, address = %listener.local_addr()?, "API listening");
    axum::serve(listener, app).await.context("serve API")?;
    Ok(())
}

pub fn init_tracing() {
    let filter = EnvFilter::try_from_default_env().unwrap_or_else(|_| EnvFilter::new("info"));
    tracing_subscriber::registry()
        .with(filter)
        .with(tracing_subscriber::fmt::layer().json())
        .init();
}
