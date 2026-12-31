use anyhow::{Context, Result};
pub fn parse_http_url(value: &str) -> Result<url::Url> {
    let parsed = url::Url::parse(value).context("invalid URL")?;
    if !matches!(parsed.scheme(), "http" | "https") {
        anyhow::bail!("URL scheme must be HTTP or HTTPS");
    }
    Ok(parsed)
}
