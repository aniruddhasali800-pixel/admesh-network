use anyhow::Result;
#[tokio::main]
async fn main() -> Result<()> {
    ad_network_backend::bootstrap::init_tracing();
    tracing::info!("worker process started; no durable job handlers are registered yet");
    tokio::signal::ctrl_c().await?;
    Ok(())
}
