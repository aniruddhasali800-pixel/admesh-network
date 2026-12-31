#[tokio::main]
async fn main() -> anyhow::Result<()> {
    ad_network_backend::bootstrap::run_api().await
}
