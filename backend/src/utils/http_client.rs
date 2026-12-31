use anyhow::{Context, Result, bail};
use reqwest::redirect::Policy;
use std::{
    net::{IpAddr, Ipv4Addr, Ipv6Addr, SocketAddr},
    time::Duration,
};
use tokio::net::lookup_host;
use url::Url;

const MAX_REDIRECTS: usize = 3;
const MAX_RESPONSE_BYTES: usize = 16 * 1024;
const REQUEST_TIMEOUT: Duration = Duration::from_secs(5);

/// Checks whether an IP address is unsafe for outbound server requests (SSRF protection).
pub fn is_forbidden_ip(ip: IpAddr) -> bool {
    match ip {
        IpAddr::V4(v4) => is_forbidden_ipv4(v4),
        IpAddr::V6(v6) => is_forbidden_ipv6(v6),
    }
}

fn is_forbidden_ipv4(ip: Ipv4Addr) -> bool {
    let o = ip.octets();
    ip.is_loopback()
        || ip.is_private()
        || ip.is_link_local() // Includes 169.254.169.254 cloud metadata
        || ip.is_multicast()
        || ip.is_broadcast()
        || ip.is_unspecified()
        || ip.is_documentation()
        // 0.0.0.0/8 ("this network")
        || o[0] == 0
        // 100.64.0.0/10 (Carrier-grade NAT)
        || (o[0] == 100 && (o[1] & 0b1100_0000) == 64)
        // 192.0.0.0/24 (IETF protocol assignments)
        || (o[0] == 192 && o[1] == 0 && o[2] == 0)
        // 198.18.0.0/15 (Benchmarking)
        || (o[0] == 198 && (o[1] == 18 || o[1] == 19))
        // 240.0.0.0/4 (Reserved)
        || o[0] >= 240
}

fn is_forbidden_ipv6(ip: Ipv6Addr) -> bool {
    if let Some(v4) = ip.to_ipv4_mapped() {
        return is_forbidden_ipv4(v4);
    }
    let segs = ip.segments();
    ip.is_loopback()
        || ip.is_unspecified()
        || ip.is_multicast()
        // fc00::/7 Unique local address
        || (segs[0] & 0xfe00) == 0xfc00
        // fe80::/10 Link-local
        || (segs[0] & 0xffc0) == 0xfe80
        // 2001:db8::/32 Documentation
        || (segs[0] == 0x2001 && segs[1] == 0x0db8)
}

pub fn validate_public_url_syntax(raw_url: &Url) -> Result<()> {
    if !matches!(raw_url.scheme(), "http" | "https") {
        bail!("only http and https URLs are allowed");
    }
    if !raw_url.username().is_empty() || raw_url.password().is_some() {
        bail!("embedded URL credentials are not allowed");
    }
    let host = raw_url
        .host_str()
        .context("URL must include a hostname")?
        .to_ascii_lowercase();

    if host == "localhost"
        || host.ends_with(".localhost")
        || host.ends_with(".local")
        || host.ends_with(".internal")
        || host.ends_with(".arpa")
    {
        bail!("internal or reserved hostname '{host}' is not allowed");
    }
    if let Ok(ip) = host.parse::<IpAddr>() {
        if is_forbidden_ip(ip) {
            bail!("private or loopback IP destination '{ip}' is forbidden");
        }
        bail!("raw IP URLs are not allowed for domain verification");
    }
    Ok(())
}

/// Resolves DNS and validates that every resolved IP is public before returning a pinned SocketAddr.
pub async fn resolve_and_validate_url(raw_url: &Url) -> Result<SocketAddr> {
    validate_public_url_syntax(raw_url)?;
    let host = raw_url.host_str().context("URL missing host")?;
    let port = raw_url
        .port_or_known_default()
        .context("URL missing port")?;

    let addrs: Vec<SocketAddr> = lookup_host((host, port))
        .await
        .with_context(|| format!("DNS lookup failed for {host}"))?
        .collect();

    if addrs.is_empty() {
        bail!("DNS returned no addresses for {host}");
    }

    for addr in &addrs {
        if is_forbidden_ip(addr.ip()) {
            bail!(
                "blocked SSRF destination: host '{host}' resolved to forbidden IP {}",
                addr.ip()
            );
        }
    }

    Ok(addrs[0])
}

/// Fetches a verification file with SSRF protection, pinned DNS resolution, bounded redirects, and size/time limits.
pub async fn safe_fetch_verification_text(initial_url: &Url) -> Result<String> {
    let mut current_url = initial_url.clone();

    for hop in 0..=MAX_REDIRECTS {
        let pinned_addr = resolve_and_validate_url(&current_url).await?;
        let host = current_url
            .host_str()
            .context("URL missing host")?
            .to_string();

        let client = reqwest::Client::builder()
            .redirect(Policy::none())
            .timeout(REQUEST_TIMEOUT)
            .resolve(&host, pinned_addr)
            .user_agent("NorthstarDomainVerifier/1.0")
            .build()
            .context("build SSRF-protected HTTP client")?;

        let response = client
            .get(current_url.clone())
            .send()
            .await
            .with_context(|| format!("HTTP verification request failed for {current_url}"))?;

        if response.status().is_redirection() {
            if hop == MAX_REDIRECTS {
                bail!("too many HTTP redirects during domain verification");
            }
            let location = response
                .headers()
                .get(reqwest::header::LOCATION)
                .and_then(|v| v.to_str().ok())
                .context("redirect response missing Location header")?;
            let next_url = current_url
                .join(location)
                .context("invalid redirect target URL")?;
            // Reject cross-scheme downgrade or unsafe redirect targets immediately.
            validate_public_url_syntax(&next_url)?;
            current_url = next_url;
            continue;
        }

        if !response.status().is_success() {
            bail!("HTTP verification returned status {}", response.status());
        }

        let bytes = response
            .bytes()
            .await
            .context("read HTTP verification response body")?;
        if bytes.len() > MAX_RESPONSE_BYTES {
            bail!("verification file exceeded {MAX_RESPONSE_BYTES} byte limit");
        }

        return String::from_utf8(bytes.to_vec())
            .context("verification file must be valid UTF-8 text");
    }

    bail!("redirect limit exceeded")
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn blocks_private_loopback_metadata_and_link_local_ips() {
        for raw in [
            "127.0.0.1",
            "10.0.0.5",
            "172.16.0.1",
            "192.168.1.10",
            "169.254.169.254",
            "100.64.0.1",
            "0.0.0.0",
            "::1",
            "fe80::1",
            "fc00::1",
        ] {
            let ip: IpAddr = raw.parse().unwrap();
            assert!(is_forbidden_ip(ip), "expected {raw} to be blocked");
        }

        let public_v4: IpAddr = "93.184.216.34".parse().unwrap();
        assert!(!is_forbidden_ip(public_v4));
    }

    #[test]
    fn rejects_unsafe_urls_and_redirects() {
        for bad in [
            "file:///etc/passwd",
            "http://localhost/.well-known/northstar-verification.txt",
            "http://127.0.0.1/.well-known/northstar-verification.txt",
            "http://169.254.169.254/latest/meta-data",
            "https://user:pass@example.com/file.txt",
            "https://internal.local/file.txt",
        ] {
            let parsed = Url::parse(bad).unwrap();
            assert!(
                validate_public_url_syntax(&parsed).is_err(),
                "expected {bad} to be rejected"
            );
        }

        let good =
            Url::parse("https://example.com/.well-known/northstar-verification.txt").unwrap();
        assert!(validate_public_url_syntax(&good).is_ok());
    }
}
