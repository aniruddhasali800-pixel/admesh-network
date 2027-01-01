use crate::utils::http_client::{safe_fetch_verification_text, validate_public_url_syntax};
use anyhow::{Context, Result, bail};
use async_trait::async_trait;
use chrono::{DateTime, Utc};
use serde::{Deserialize, Serialize};
use std::{net::IpAddr, time::Duration};
use tokio::net::UdpSocket;
use url::Url;
use uuid::Uuid;

pub const DEFAULT_CHALLENGE_TTL_HOURS: i64 = 24;

#[derive(Clone, Copy, Debug, Eq, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum VerificationMethod {
    DnsTxt,
    HttpFile,
}

impl VerificationMethod {
    pub fn as_str(self) -> &'static str {
        match self {
            Self::DnsTxt => "dns_txt",
            Self::HttpFile => "http_file",
        }
    }

    pub fn from_db_str(raw: &str) -> Result<Self> {
        match raw {
            "dns_txt" => Ok(Self::DnsTxt),
            "http_file" => Ok(Self::HttpFile),
            other => bail!("unsupported verification method '{other}'"),
        }
    }
}

#[derive(Clone, Copy, Debug, Eq, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum DomainVerificationStatus {
    Pending,
    Verified,
    Failed,
    Expired,
}

impl DomainVerificationStatus {
    pub fn as_str(self) -> &'static str {
        match self {
            Self::Pending => "pending",
            Self::Verified => "verified",
            Self::Failed => "failed",
            Self::Expired => "expired",
        }
    }

    pub fn from_db_str(raw: &str) -> Self {
        match raw {
            "verified" => Self::Verified,
            "failed" => Self::Failed,
            "expired" => Self::Expired,
            _ => Self::Pending,
        }
    }
}

#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct DomainChallengeRecord {
    pub id: Uuid,
    pub website_id: Uuid,
    pub hostname: String,
    pub method: VerificationMethod,
    pub challenge_hash: Vec<u8>,
    pub status: DomainVerificationStatus,
    pub expires_at: Option<DateTime<Utc>>,
    pub verified_at: Option<DateTime<Utc>>,
    pub last_checked_at: Option<DateTime<Utc>>,
    pub last_error: Option<String>,
    pub created_at: DateTime<Utc>,
    pub updated_at: DateTime<Utc>,
}

#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct VerificationHistoryEntry {
    pub id: Uuid,
    pub domain_id: Uuid,
    pub website_id: Uuid,
    pub method: VerificationMethod,
    pub outcome: String,
    pub detail: Option<String>,
    pub checked_at: DateTime<Utc>,
}

#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct VerificationInstructions {
    pub method: VerificationMethod,
    pub dns_record_type: Option<String>,
    pub dns_host: Option<String>,
    pub dns_value: Option<String>,
    pub http_file_url: Option<String>,
    pub http_file_content: Option<String>,
}

/// Normalizes either a bare domain or HTTP/HTTPS URL into `(hostname, canonical_url)`.
/// Rejects invalid URLs, embedded credentials, non-HTTP(S) schemes, raw IPs, and internal domains.
pub fn normalize_and_validate_domain(input: &str) -> Result<(String, String)> {
    let trimmed = input.trim();
    if trimmed.is_empty() {
        bail!("domain or URL must not be empty");
    }
    if trimmed.contains(char::is_whitespace) {
        bail!("domain or URL must not contain whitespace");
    }

    let with_scheme = if trimmed.contains("://") {
        trimmed.to_string()
    } else {
        format!("https://{trimmed}")
    };

    let parsed = Url::parse(&with_scheme).context("invalid domain or URL format")?;
    validate_public_url_syntax(&parsed)?;

    let raw_host = parsed
        .host_str()
        .context("URL must include a hostname")?
        .trim_end_matches('.')
        .to_ascii_lowercase();

    if raw_host.is_empty() || raw_host.len() > 253 {
        bail!("hostname length is out of bounds");
    }
    if raw_host.parse::<IpAddr>().is_ok() {
        bail!("raw IP addresses are not valid website domains");
    }
    if !raw_host.contains('.') {
        bail!("domain must include a top-level domain (for example, example.com)");
    }

    for label in raw_host.split('.') {
        if label.is_empty() || label.len() > 63 {
            bail!("invalid DNS label in hostname '{raw_host}'");
        }
        if label.starts_with('-') || label.ends_with('-') {
            bail!("DNS label '{label}' cannot start or end with a hyphen");
        }
        if !label
            .chars()
            .all(|c| c.is_ascii_lowercase() || c.is_ascii_digit() || c == '-')
        {
            bail!("invalid character in domain label '{label}'");
        }
    }

    if let Some(port) = parsed.port() {
        let canonical = format!("https://{raw_host}:{port}");
        return Ok((raw_host, canonical));
    }

    Ok((raw_host.clone(), format!("https://{raw_host}")))
}

pub fn build_verification_instructions(
    hostname: &str,
    method: VerificationMethod,
    token: &str,
) -> VerificationInstructions {
    let formatted_value = format!("adnetwork-verification={token}");
    match method {
        VerificationMethod::DnsTxt => VerificationInstructions {
            method,
            dns_record_type: Some("TXT".to_string()),
            dns_host: Some(format!("_adnetwork-verification.{hostname}")),
            dns_value: Some(formatted_value),
            http_file_url: None,
            http_file_content: None,
        },
        VerificationMethod::HttpFile => VerificationInstructions {
            method,
            dns_record_type: None,
            dns_host: None,
            dns_value: None,
            http_file_url: Some(format!(
                "https://{hostname}/.well-known/adnetwork-verification.txt"
            )),
            http_file_content: Some(formatted_value),
        },
    }
}

#[async_trait]
pub trait DnsTxtLookup: Send + Sync {
    async fn lookup_txt(&self, hostname: &str) -> Result<Vec<String>>;
}

#[async_trait]
pub trait HttpChallengeFetcher: Send + Sync {
    async fn fetch_verification_file(&self, url: &Url) -> Result<String>;
}

/// Pure-Rust RFC 1035 DNS TXT resolver over UDP with bounded timeout.
pub struct SystemDnsTxtLookup {
    resolver_addr: String,
}

impl Default for SystemDnsTxtLookup {
    fn default() -> Self {
        let resolver_addr =
            std::env::var("DNS_RESOLVER_ADDR").unwrap_or_else(|_| "1.1.1.1:53".to_string());
        Self { resolver_addr }
    }
}

#[async_trait]
impl DnsTxtLookup for SystemDnsTxtLookup {
    async fn lookup_txt(&self, hostname: &str) -> Result<Vec<String>> {
        let query = encode_dns_txt_query(hostname)?;
        let udp_result = async {
            let socket = UdpSocket::bind("0.0.0.0:0")
                .await
                .context("bind UDP socket for DNS lookup")?;
            socket
                .connect(&self.resolver_addr)
                .await
                .with_context(|| format!("connect DNS resolver {}", self.resolver_addr))?;
            socket.send(&query).await.context("send DNS TXT query")?;

            let mut buf = [0u8; 2048];
            let len = tokio::time::timeout(Duration::from_secs(2), socket.recv(&mut buf))
                .await
                .context("DNS TXT lookup timed out")?
                .context("receive DNS response")?;
            parse_dns_txt_response(&buf[..len])
        }
        .await;

        match udp_result {
            Ok(records) => Ok(records),
            Err(udp_error) => lookup_txt_over_https(hostname).await.with_context(|| {
                format!("UDP DNS failed ({udp_error}); HTTPS DNS fallback failed")
            }),
        }
    }
}

#[derive(Debug, Deserialize)]
struct HttpsDnsAnswer {
    #[serde(rename = "type")]
    record_type: u16,
    data: String,
}

#[derive(Debug, Deserialize)]
struct HttpsDnsResponse {
    #[serde(rename = "Answer", default)]
    answers: Vec<HttpsDnsAnswer>,
}

async fn lookup_txt_over_https(hostname: &str) -> Result<Vec<String>> {
    let response = reqwest::Client::builder()
        .timeout(Duration::from_secs(5))
        .build()?
        .get("https://cloudflare-dns.com/dns-query")
        .query(&[("name", hostname), ("type", "TXT")])
        .header(reqwest::header::ACCEPT, "application/dns-json")
        .send()
        .await?
        .error_for_status()?
        .json::<HttpsDnsResponse>()
        .await?;

    Ok(response
        .answers
        .into_iter()
        .filter(|answer| answer.record_type == 16)
        .map(|answer| decode_doh_txt(&answer.data))
        .collect())
}

fn decode_doh_txt(raw: &str) -> String {
    if !raw.contains('"') {
        return raw.to_string();
    }

    let mut decoded = String::new();
    let mut in_quote = false;
    let mut escaped = false;
    for ch in raw.chars() {
        if escaped {
            decoded.push(ch);
            escaped = false;
        } else if ch == '\\' && in_quote {
            escaped = true;
        } else if ch == '"' {
            in_quote = !in_quote;
        } else if in_quote {
            decoded.push(ch);
        }
    }
    decoded
}

pub struct SafeHttpChallengeFetcher;

#[async_trait]
impl HttpChallengeFetcher for SafeHttpChallengeFetcher {
    async fn fetch_verification_file(&self, url: &Url) -> Result<String> {
        safe_fetch_verification_text(url).await
    }
}

fn encode_dns_txt_query(hostname: &str) -> Result<Vec<u8>> {
    let mut pkt = Vec::with_capacity(64);
    // Transaction ID, standard query RD=1, QDCOUNT=1
    pkt.extend_from_slice(&[
        0x12, 0x34, 0x01, 0x00, 0x00, 0x01, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00,
    ]);
    for label in hostname.trim_end_matches('.').split('.') {
        if label.is_empty() || label.len() > 63 {
            bail!("invalid DNS label '{label}'");
        }
        pkt.push(label.len() as u8);
        pkt.extend_from_slice(label.as_bytes());
    }
    pkt.push(0); // Root terminator
    pkt.extend_from_slice(&16u16.to_be_bytes()); // TYPE = TXT
    pkt.extend_from_slice(&1u16.to_be_bytes()); // CLASS = IN
    Ok(pkt)
}

fn skip_dns_name(packet: &[u8], mut offset: usize) -> Result<usize> {
    let mut hops = 0usize;
    while offset < packet.len() {
        let len = packet[offset];
        if (len & 0xC0) == 0xC0 {
            if offset + 1 >= packet.len() {
                bail!("truncated DNS name pointer");
            }
            return Ok(offset + 2);
        }
        offset += 1;
        if len == 0 {
            return Ok(offset);
        }
        offset += len as usize;
        hops += 1;
        if hops > 128 {
            bail!("DNS name exceeded maximum label hops");
        }
    }
    bail!("truncated DNS name")
}

fn parse_dns_txt_response(packet: &[u8]) -> Result<Vec<String>> {
    if packet.len() < 12 {
        bail!("DNS response too short");
    }
    let qdcount = u16::from_be_bytes([packet[4], packet[5]]);
    let ancount = u16::from_be_bytes([packet[6], packet[7]]);

    let mut offset = 12usize;
    for _ in 0..qdcount {
        offset = skip_dns_name(packet, offset)?;
        offset = offset.checked_add(4).context("truncated DNS question")?;
        if offset > packet.len() {
            bail!("truncated DNS question");
        }
    }

    let mut records = Vec::new();
    for _ in 0..ancount {
        offset = skip_dns_name(packet, offset)?;
        if offset + 10 > packet.len() {
            bail!("truncated DNS answer header");
        }
        let rtype = u16::from_be_bytes([packet[offset], packet[offset + 1]]);
        let rdlength = u16::from_be_bytes([packet[offset + 8], packet[offset + 9]]) as usize;
        offset += 10;
        if offset + rdlength > packet.len() {
            bail!("truncated DNS answer rdata");
        }
        if rtype == 16 {
            let mut pos = offset;
            let end = offset + rdlength;
            let mut combined = String::new();
            while pos < end {
                let txt_len = packet[pos] as usize;
                pos += 1;
                if pos + txt_len > end {
                    bail!("truncated DNS TXT chunk");
                }
                if let Ok(chunk) = std::str::from_utf8(&packet[pos..pos + txt_len]) {
                    combined.push_str(chunk);
                }
                pos += txt_len;
            }
            if !combined.is_empty() {
                records.push(combined);
            }
        }
        offset += rdlength;
    }

    Ok(records)
}
