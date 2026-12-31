use anyhow::{Context, Result};
use serde::Deserialize;
use std::{env, fs, net::SocketAddr, path::Path};

#[derive(Clone, Debug, Deserialize)]
pub struct AppConfig {
    pub service_name: String,
    pub host: String,
    pub port: u16,
    #[serde(default)]
    pub log_json: bool,
    #[serde(default)]
    pub infrastructure: InfrastructureConfig,
}

#[derive(Clone, Debug, Default, Deserialize)]
pub struct InfrastructureConfig {
    #[serde(default)]
    pub postgres: bool,
    #[serde(default)]
    pub mongodb: bool,
    #[serde(default)]
    pub redis: bool,
}

impl AppConfig {
    pub fn load() -> Result<Self> {
        let path = env::var("APP_CONFIG").unwrap_or_else(|_| "config/app.json".into());
        let content =
            fs::read_to_string(Path::new(&path)).with_context(|| format!("read config {path}"))?;
        let mut config: Self = serde_json::from_str(&content).context("parse app config JSON")?;
        if let Ok(host) = env::var("APP_HOST") {
            config.host = host;
        }
        // Render injects PORT at runtime. Prefer it over APP_PORT so the service
        // always binds to the port Render routes traffic to.
        if let Ok(port) = env::var("PORT").or_else(|_| env::var("APP_PORT")) {
            config.port = port
                .parse()
                .context("PORT or APP_PORT must be a valid u16")?;
        }
        if config.service_name.trim().is_empty() {
            anyhow::bail!("service_name must not be empty");
        }
        if config.host.trim().is_empty() {
            anyhow::bail!("host must not be empty");
        }
        if config.port == 0 {
            anyhow::bail!("port must be greater than zero");
        }
        Ok(config)
    }
    pub fn socket_addr(&self) -> Result<SocketAddr> {
        format!("{}:{}", self.host, self.port)
            .parse()
            .context("invalid bind address")
    }
}
