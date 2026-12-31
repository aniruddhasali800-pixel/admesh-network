use crate::modules::{
    domains::{
        DEFAULT_CHALLENGE_TTL_HOURS, DnsTxtLookup, DomainChallengeRecord, DomainVerificationStatus,
        HttpChallengeFetcher, SafeHttpChallengeFetcher, SystemDnsTxtLookup,
        VerificationHistoryEntry, VerificationInstructions, VerificationMethod,
        build_verification_instructions, normalize_and_validate_domain,
    },
    integrations::{
        IntegrationBundle, IntegrationDiagnostics, build_integration_bundle,
        build_integration_diagnostics, render_sdk_loader_js,
    },
    placements::{
        CreatePlacementInput, PlacementRecord, PlacementStatus, UpdatePlacementInput,
        validate_placement_input,
    },
    publishers::{
        AuditLogEntry, PublisherError, PublisherProfile, PublisherStatus,
        UpdatePublisherProfileInput, repository::PublisherRepository,
    },
    website_scanner::{
        HtmlPageFetcher, SafeHtmlPageFetcher, ScanFinding, ScanStatus, WebsiteScanRecord,
        evaluate_scan_findings, extract_html_metadata,
    },
    websites::{
        CreateWebsiteInput, IntegrationStatus, UpdateWebsiteInput, WebsiteConfig, WebsiteRecord,
        WebsiteStatus, build_website_config, validate_website_fields,
    },
};
use crate::utils::crypto::{constant_time_eq, generate_verification_token, sha256_bytes};
use chrono::{Duration, Utc};
use serde::Serialize;
use std::sync::Arc;
use url::Url;
use uuid::Uuid;

#[derive(Clone, Debug)]
pub struct PublisherPrincipal {
    pub user_id: Uuid,
    pub organization_id: Uuid,
    pub display_name: String,
    pub email: Option<String>,
}

#[derive(Clone, Debug, Serialize)]
pub struct StartVerificationOutcome {
    pub challenge: VerificationChallengeView,
    pub instructions: VerificationInstructions,
}

#[derive(Clone, Debug, Serialize)]
pub struct VerificationChallengeView {
    pub id: Uuid,
    pub website_id: Uuid,
    pub hostname: String,
    pub method: VerificationMethod,
    pub status: DomainVerificationStatus,
    pub expires_at: Option<chrono::DateTime<Utc>>,
    pub verified_at: Option<chrono::DateTime<Utc>>,
    pub last_checked_at: Option<chrono::DateTime<Utc>>,
    pub last_error: Option<String>,
}

impl From<&DomainChallengeRecord> for VerificationChallengeView {
    fn from(c: &DomainChallengeRecord) -> Self {
        Self {
            id: c.id,
            website_id: c.website_id,
            hostname: c.hostname.clone(),
            method: c.method,
            status: c.status,
            expires_at: c.expires_at,
            verified_at: c.verified_at,
            last_checked_at: c.last_checked_at,
            last_error: c.last_error.clone(),
        }
    }
}

#[derive(Clone, Debug, Serialize)]
pub struct VerificationStatusSnapshot {
    pub website_id: Uuid,
    pub domain: String,
    pub website_status: WebsiteStatus,
    pub challenge: Option<VerificationChallengeView>,
    pub history: Vec<VerificationHistoryEntry>,
}

#[derive(Clone, Debug, Serialize)]
pub struct VerificationCheckOutcome {
    pub verified: bool,
    pub challenge: VerificationChallengeView,
    pub website_status: WebsiteStatus,
    pub detail: String,
}

#[derive(Clone)]
pub struct PublisherService {
    repo: Arc<dyn PublisherRepository>,
    dns: Arc<dyn DnsTxtLookup>,
    http: Arc<dyn HttpChallengeFetcher>,
    scanner: Arc<dyn HtmlPageFetcher>,
}

impl PublisherService {
    pub fn new(repo: Arc<dyn PublisherRepository>) -> Self {
        Self {
            repo,
            dns: Arc::new(SystemDnsTxtLookup::default()),
            http: Arc::new(SafeHttpChallengeFetcher),
            scanner: Arc::new(SafeHtmlPageFetcher),
        }
    }

    pub fn with_verifiers(
        repo: Arc<dyn PublisherRepository>,
        dns: Arc<dyn DnsTxtLookup>,
        http: Arc<dyn HttpChallengeFetcher>,
    ) -> Self {
        Self {
            repo,
            dns,
            http,
            scanner: Arc::new(SafeHtmlPageFetcher),
        }
    }

    pub fn with_verifiers_and_scanner(
        repo: Arc<dyn PublisherRepository>,
        dns: Arc<dyn DnsTxtLookup>,
        http: Arc<dyn HttpChallengeFetcher>,
        scanner: Arc<dyn HtmlPageFetcher>,
    ) -> Self {
        Self {
            repo,
            dns,
            http,
            scanner,
        }
    }

    pub async fn get_me(
        &self,
        principal: &PublisherPrincipal,
    ) -> Result<PublisherProfile, PublisherError> {
        self.repo
            .ensure_publisher_for_org(
                principal.organization_id,
                &principal.display_name,
                principal.email.as_deref(),
            )
            .await
    }

    pub async fn update_profile(
        &self,
        principal: &PublisherPrincipal,
        mut input: UpdatePublisherProfileInput,
    ) -> Result<PublisherProfile, PublisherError> {
        self.get_me(principal).await?;

        if let Some(ref name) = input.display_name {
            if name.trim().is_empty() || name.trim().len() > 120 {
                return Err(PublisherError::Validation(
                    "display_name must be between 1 and 120 characters".into(),
                ));
            }
            input.display_name = Some(name.trim().to_string());
        }
        if let Some(Some(webhook)) = input
            .settings
            .as_ref()
            .and_then(|s| s.webhook_url.as_ref().map(Some))
        {
            let parsed = Url::parse(webhook).map_err(|_| {
                PublisherError::Validation("settings.webhook_url must be a valid URL".into())
            })?;
            crate::utils::http_client::validate_public_url_syntax(&parsed)
                .map_err(|e| PublisherError::Validation(e.to_string()))?;
        }

        self.repo
            .update_publisher_profile(principal.organization_id, input)
            .await
    }

    pub async fn list_websites(
        &self,
        principal: &PublisherPrincipal,
    ) -> Result<Vec<WebsiteRecord>, PublisherError> {
        let publisher = self.get_me(principal).await?;
        self.repo.list_websites(publisher.id).await
    }

    pub async fn register_website(
        &self,
        principal: &PublisherPrincipal,
        input: CreateWebsiteInput,
    ) -> Result<WebsiteRecord, PublisherError> {
        let publisher = self.get_me(principal).await?;
        if publisher.status == PublisherStatus::Suspended {
            return Err(PublisherError::Forbidden(
                "suspended publishers cannot register new websites".into(),
            ));
        }

        validate_website_fields(&input.name, &input.category, &input.language)
            .map_err(|e| PublisherError::Validation(e.to_string()))?;
        let (domain, canonical_url) = normalize_and_validate_domain(&input.domain)
            .map_err(|e| PublisherError::Validation(e.to_string()))?;

        let now = Utc::now();
        let website_id = Uuid::new_v4();
        let record = WebsiteRecord {
            id: website_id,
            public_site_id: format!("site_{}", website_id.simple()),
            organization_id: principal.organization_id,
            publisher_id: publisher.id,
            name: input.name.trim().to_string(),
            domain,
            canonical_url,
            category: input.category.trim().to_string(),
            description: input.description.trim().to_string(),
            country: input.country.trim().to_string(),
            language: input.language.trim().to_string(),
            status: WebsiteStatus::PendingVerification,
            integration_status: IntegrationStatus::PendingDomainVerification,
            config_version: 1,
            created_at: now,
            updated_at: now,
        };

        self.repo.create_website(record).await
    }

    pub async fn get_website(
        &self,
        principal: &PublisherPrincipal,
        website_id: Uuid,
    ) -> Result<WebsiteRecord, PublisherError> {
        let publisher = self.get_me(principal).await?;
        self.repo
            .get_website_by_id(publisher.id, website_id)
            .await?
            .ok_or_else(|| PublisherError::NotFound("website not found".into()))
    }

    pub async fn update_website(
        &self,
        principal: &PublisherPrincipal,
        website_id: Uuid,
        input: UpdateWebsiteInput,
    ) -> Result<WebsiteRecord, PublisherError> {
        let mut site = self.get_website(principal, website_id).await?;
        let mut domain_changed = false;

        if let Some(name) = input.name {
            if name.trim().is_empty() || name.trim().len() > 120 {
                return Err(PublisherError::Validation(
                    "website name must be between 1 and 120 characters".into(),
                ));
            }
            site.name = name.trim().to_string();
        }
        if let Some(raw_domain) = input.domain {
            let (norm, canonical) = normalize_and_validate_domain(&raw_domain)
                .map_err(|e| PublisherError::Validation(e.to_string()))?;
            if norm != site.domain {
                site.domain = norm;
                site.canonical_url = canonical;
                site.status = WebsiteStatus::PendingVerification;
                site.integration_status = IntegrationStatus::PendingDomainVerification;
                domain_changed = true;
            }
        }
        if let Some(category) = input.category {
            if category.trim().is_empty() {
                return Err(PublisherError::Validation(
                    "category must not be empty".into(),
                ));
            }
            site.category = category.trim().to_string();
        }
        if let Some(desc) = input.description {
            site.description = desc.trim().to_string();
        }
        if let Some(country) = input.country {
            site.country = country.trim().to_string();
        }
        if let Some(language) = input.language {
            if language.trim().is_empty() {
                return Err(PublisherError::Validation(
                    "language must not be empty".into(),
                ));
            }
            site.language = language.trim().to_string();
        }
        if let Some(status) = input.status {
            // Never allow client to force Verified status directly via PATCH.
            if status == WebsiteStatus::Verified && site.status != WebsiteStatus::Verified {
                return Err(PublisherError::Validation(
                    "website status cannot be set to verified without domain verification".into(),
                ));
            }
            site.status = status;
        }
        if domain_changed || site.config_version >= 1 {
            site.config_version += 1;
        }
        site.updated_at = Utc::now();

        self.repo.update_website(site).await
    }

    pub async fn delete_website(
        &self,
        principal: &PublisherPrincipal,
        website_id: Uuid,
    ) -> Result<(), PublisherError> {
        let publisher = self.get_me(principal).await?;
        let removed = self.repo.delete_website(publisher.id, website_id).await?;
        if !removed {
            return Err(PublisherError::NotFound("website not found".into()));
        }
        Ok(())
    }

    pub async fn start_domain_verification(
        &self,
        principal: &PublisherPrincipal,
        website_id: Uuid,
        method: VerificationMethod,
    ) -> Result<StartVerificationOutcome, PublisherError> {
        let site = self.get_website(principal, website_id).await?;
        let token = generate_verification_token();
        let formatted_value = format!("adnetwork-verification={token}");
        let challenge_hash = sha256_bytes(formatted_value.as_bytes()).to_vec();
        let now = Utc::now();

        let record = DomainChallengeRecord {
            id: Uuid::new_v4(),
            website_id: site.id,
            hostname: site.domain.clone(),
            method,
            challenge_hash,
            status: DomainVerificationStatus::Pending,
            expires_at: Some(now + Duration::hours(DEFAULT_CHALLENGE_TTL_HOURS)),
            verified_at: None,
            last_checked_at: None,
            last_error: None,
            created_at: now,
            updated_at: now,
        };

        let saved = self.repo.upsert_domain_challenge(record).await?;
        let instructions = build_verification_instructions(&site.domain, method, &token);

        self.repo
            .record_audit_log(AuditLogEntry {
                id: Uuid::new_v4(),
                organization_id: principal.organization_id,
                actor_user_id: Some(principal.user_id),
                action: "domain_verification_started".to_string(),
                resource_type: "website".to_string(),
                resource_id: Some(site.id.to_string()),
                detail: serde_json::json!({
                    "domain": site.domain,
                    "method": method.as_str(),
                    "challenge_id": saved.id,
                }),
                created_at: now,
            })
            .await?;

        Ok(StartVerificationOutcome {
            challenge: VerificationChallengeView::from(&saved),
            instructions,
        })
    }

    pub async fn get_domain_verification(
        &self,
        principal: &PublisherPrincipal,
        website_id: Uuid,
    ) -> Result<VerificationStatusSnapshot, PublisherError> {
        let site = self.get_website(principal, website_id).await?;
        let mut challenge = self.repo.get_domain_challenge(site.id).await?;
        if let Some(ref mut ch) = challenge
            && ch.status == DomainVerificationStatus::Pending
            && ch.expires_at.is_some_and(|exp| exp <= Utc::now())
        {
            ch.status = DomainVerificationStatus::Expired;
        }
        let history = self.repo.list_verification_history(site.id).await?;

        Ok(VerificationStatusSnapshot {
            website_id: site.id,
            domain: site.domain,
            website_status: site.status,
            challenge: challenge.as_ref().map(VerificationChallengeView::from),
            history,
        })
    }

    pub async fn check_domain_verification(
        &self,
        principal: &PublisherPrincipal,
        website_id: Uuid,
    ) -> Result<VerificationCheckOutcome, PublisherError> {
        let mut site = self.get_website(principal, website_id).await?;
        let mut challenge = self
            .repo
            .get_domain_challenge(site.id)
            .await?
            .ok_or_else(|| {
                PublisherError::Validation(
                    "no active verification challenge found; start verification first".into(),
                )
            })?;

        let now = Utc::now();
        if challenge.expires_at.is_some_and(|exp| exp <= now) {
            challenge.status = DomainVerificationStatus::Expired;
            challenge.last_checked_at = Some(now);
            challenge.last_error =
                Some("verification challenge has expired; issue a new challenge".into());
            challenge.updated_at = now;
            let updated = self.repo.upsert_domain_challenge(challenge).await?;
            self.repo
                .record_verification_history(VerificationHistoryEntry {
                    id: Uuid::new_v4(),
                    domain_id: updated.id,
                    website_id: site.id,
                    method: updated.method,
                    outcome: "expired".into(),
                    detail: updated.last_error.clone(),
                    checked_at: now,
                })
                .await?;
            self.repo
                .record_audit_log(AuditLogEntry {
                    id: Uuid::new_v4(),
                    organization_id: principal.organization_id,
                    actor_user_id: Some(principal.user_id),
                    action: "domain_verification_expired".to_string(),
                    resource_type: "website".to_string(),
                    resource_id: Some(site.id.to_string()),
                    detail: serde_json::json!({
                        "domain": updated.hostname,
                        "method": updated.method.as_str(),
                        "challenge_id": updated.id,
                    }),
                    created_at: now,
                })
                .await?;
            return Err(PublisherError::ChallengeExpired(
                "verification challenge expired; call /verify to generate a new token".into(),
            ));
        }

        let check_res = match challenge.method {
            VerificationMethod::DnsTxt => {
                let target_host = format!("_adnetwork-verification.{}", challenge.hostname);
                match self.dns.lookup_txt(&target_host).await {
                    Ok(records) => {
                        let matched = records.iter().any(|rec| {
                            let digest = sha256_bytes(rec.trim().as_bytes());
                            constant_time_eq(&digest, &challenge.challenge_hash)
                        });
                        if matched {
                            Ok("DNS TXT verification succeeded".to_string())
                        } else {
                            Err(format!("no matching TXT challenge found at {target_host}"))
                        }
                    }
                    Err(err) => Err(format!("DNS TXT lookup failed: {err}")),
                }
            }
            VerificationMethod::HttpFile => {
                let url_str = format!(
                    "https://{}/.well-known/adnetwork-verification.txt",
                    challenge.hostname
                );
                let parsed =
                    Url::parse(&url_str).map_err(|e| PublisherError::Validation(e.to_string()))?;
                match self.http.fetch_verification_file(&parsed).await {
                    Ok(body) => {
                        let matched = body.lines().any(|line| {
                            let digest = sha256_bytes(line.trim().as_bytes());
                            constant_time_eq(&digest, &challenge.challenge_hash)
                        });
                        if matched {
                            Ok("HTTP verification file matched expected challenge".to_string())
                        } else {
                            Err(format!(
                                "verification file at {url_str} did not contain the expected token"
                            ))
                        }
                    }
                    Err(err) => Err(format!("HTTP verification failed: {err}")),
                }
            }
        };

        match check_res {
            Ok(detail) => {
                challenge.status = DomainVerificationStatus::Verified;
                challenge.verified_at = Some(now);
                challenge.last_checked_at = Some(now);
                challenge.last_error = None;
                challenge.updated_at = now;
                let updated_ch = self.repo.upsert_domain_challenge(challenge).await?;

                site.status = WebsiteStatus::Verified;
                site.config_version += 1;
                let placements = self
                    .repo
                    .list_placements(principal.organization_id, site.id)
                    .await?;
                let has_enabled = placements
                    .iter()
                    .any(|p| p.status == PlacementStatus::Enabled);
                site.integration_status = if has_enabled {
                    IntegrationStatus::ReadyForSdkIntegration
                } else {
                    IntegrationStatus::NotConfigured
                };
                site.updated_at = now;
                let updated_site = self.repo.update_website(site).await?;

                self.repo
                    .record_verification_history(VerificationHistoryEntry {
                        id: Uuid::new_v4(),
                        domain_id: updated_ch.id,
                        website_id: updated_site.id,
                        method: updated_ch.method,
                        outcome: "verified".into(),
                        detail: Some(detail.clone()),
                        checked_at: now,
                    })
                    .await?;
                self.repo
                    .record_audit_log(AuditLogEntry {
                        id: Uuid::new_v4(),
                        organization_id: principal.organization_id,
                        actor_user_id: Some(principal.user_id),
                        action: "domain_verification_succeeded".to_string(),
                        resource_type: "website".to_string(),
                        resource_id: Some(updated_site.id.to_string()),
                        detail: serde_json::json!({
                            "domain": updated_ch.hostname,
                            "method": updated_ch.method.as_str(),
                            "challenge_id": updated_ch.id,
                        }),
                        created_at: now,
                    })
                    .await?;

                Ok(VerificationCheckOutcome {
                    verified: true,
                    challenge: VerificationChallengeView::from(&updated_ch),
                    website_status: updated_site.status,
                    detail,
                })
            }
            Err(err_msg) => {
                challenge.status = DomainVerificationStatus::Failed;
                challenge.last_checked_at = Some(now);
                challenge.last_error = Some(err_msg.clone());
                challenge.updated_at = now;
                let updated_ch = self.repo.upsert_domain_challenge(challenge).await?;

                self.repo
                    .record_verification_history(VerificationHistoryEntry {
                        id: Uuid::new_v4(),
                        domain_id: updated_ch.id,
                        website_id: site.id,
                        method: updated_ch.method,
                        outcome: "failed".into(),
                        detail: Some(err_msg.clone()),
                        checked_at: now,
                    })
                    .await?;
                self.repo
                    .record_audit_log(AuditLogEntry {
                        id: Uuid::new_v4(),
                        organization_id: principal.organization_id,
                        actor_user_id: Some(principal.user_id),
                        action: "domain_verification_failed".to_string(),
                        resource_type: "website".to_string(),
                        resource_id: Some(site.id.to_string()),
                        detail: serde_json::json!({
                            "domain": updated_ch.hostname,
                            "method": updated_ch.method.as_str(),
                            "challenge_id": updated_ch.id,
                            "error": err_msg,
                        }),
                        created_at: now,
                    })
                    .await?;

                Ok(VerificationCheckOutcome {
                    verified: false,
                    challenge: VerificationChallengeView::from(&updated_ch),
                    website_status: site.status,
                    detail: err_msg,
                })
            }
        }
    }

    pub async fn get_website_config(
        &self,
        principal: &PublisherPrincipal,
        website_id: Uuid,
    ) -> Result<WebsiteConfig, PublisherError> {
        let site = self.get_website(principal, website_id).await?;
        let placements = self
            .repo
            .list_placements(principal.organization_id, site.id)
            .await?;
        Ok(build_website_config(&site, &placements))
    }

    pub async fn refresh_website_config(
        &self,
        principal: &PublisherPrincipal,
        website_id: Uuid,
    ) -> Result<WebsiteConfig, PublisherError> {
        let site = self.get_website(principal, website_id).await?;
        let placements = self
            .repo
            .list_placements(principal.organization_id, site.id)
            .await?;
        let has_enabled = placements
            .iter()
            .any(|p| p.status == PlacementStatus::Enabled);
        let next_int_status = if site.status == WebsiteStatus::Verified {
            Some(if has_enabled {
                IntegrationStatus::ReadyForSdkIntegration
            } else {
                IntegrationStatus::NotConfigured
            })
        } else {
            Some(IntegrationStatus::PendingDomainVerification)
        };
        self.repo
            .bump_website_config_version(site.id, next_int_status)
            .await?;
        let refreshed_site = self.get_website(principal, website_id).await?;

        self.repo
            .record_audit_log(AuditLogEntry {
                id: Uuid::new_v4(),
                organization_id: principal.organization_id,
                actor_user_id: Some(principal.user_id),
                action: "website_config_refreshed".to_string(),
                resource_type: "website".to_string(),
                resource_id: Some(refreshed_site.id.to_string()),
                detail: serde_json::json!({
                    "public_site_id": refreshed_site.public_site_id,
                    "config_version": refreshed_site.config_version,
                }),
                created_at: Utc::now(),
            })
            .await?;

        Ok(build_website_config(&refreshed_site, &placements))
    }

    pub async fn get_public_website_config(
        &self,
        public_site_id: &str,
    ) -> Result<WebsiteConfig, PublisherError> {
        let trimmed = public_site_id.trim();
        if trimmed.is_empty() || trimmed.len() > 80 {
            return Err(PublisherError::Validation("invalid public_site_id".into()));
        }
        let site = self
            .repo
            .get_website_by_public_site_id(trimmed)
            .await?
            .ok_or_else(|| PublisherError::NotFound("website configuration not found".into()))?;
        let placements = self
            .repo
            .list_placements(site.organization_id, site.id)
            .await?;
        Ok(build_website_config(&site, &placements))
    }

    pub async fn list_audit_logs(
        &self,
        principal: &PublisherPrincipal,
    ) -> Result<Vec<AuditLogEntry>, PublisherError> {
        self.repo.list_audit_logs(principal.organization_id).await
    }

    pub async fn scan_website(
        &self,
        principal: &PublisherPrincipal,
        website_id: Uuid,
    ) -> Result<WebsiteScanRecord, PublisherError> {
        let site = self.get_website(principal, website_id).await?;
        let placements = self
            .repo
            .list_placements(principal.organization_id, site.id)
            .await?;
        let enabled_count = placements
            .iter()
            .filter(|p| p.status == PlacementStatus::Enabled)
            .count();

        let target_url = Url::parse(&site.canonical_url)
            .map_err(|e| PublisherError::Validation(format!("invalid website URL: {e}")))?;
        let now = Utc::now();

        let record = match self.scanner.fetch_page(&target_url).await {
            Ok(page) => {
                let has_https = page.final_url.starts_with("https://");
                let meta = extract_html_metadata(&page.body, &site.public_site_id);
                let findings =
                    evaluate_scan_findings(has_https, page.status_code, &meta, enabled_count);

                WebsiteScanRecord {
                    id: Uuid::new_v4(),
                    organization_id: principal.organization_id,
                    website_id: site.id,
                    target_url: page.final_url,
                    status: ScanStatus::Completed,
                    http_status: Some(i32::from(page.status_code)),
                    content_type: page.content_type,
                    page_title: meta.page_title,
                    meta_description: meta.meta_description,
                    language: meta.language,
                    has_https,
                    has_csp_header: page.has_csp_header,
                    detected_sdk: meta.detected_sdk,
                    detected_placement_ids: meta.detected_placement_ids,
                    detected_categories: meta.detected_categories,
                    findings,
                    error_message: None,
                    scanned_at: now,
                    created_at: now,
                }
            }
            Err(err) => {
                let err_msg = err.to_string();
                WebsiteScanRecord {
                    id: Uuid::new_v4(),
                    organization_id: principal.organization_id,
                    website_id: site.id,
                    target_url: site.canonical_url.clone(),
                    status: ScanStatus::Failed,
                    http_status: None,
                    content_type: None,
                    page_title: None,
                    meta_description: None,
                    language: None,
                    has_https: site.canonical_url.starts_with("https://"),
                    has_csp_header: false,
                    detected_sdk: false,
                    detected_placement_ids: Vec::new(),
                    detected_categories: Vec::new(),
                    findings: vec![ScanFinding {
                        severity: "error".to_string(),
                        code: "scan_fetch_failed".to_string(),
                        message: err_msg.clone(),
                    }],
                    error_message: Some(err_msg),
                    scanned_at: now,
                    created_at: now,
                }
            }
        };

        let saved = self.repo.create_website_scan(record).await?;
        let action = if saved.status == ScanStatus::Completed {
            "website_scanned"
        } else {
            "website_scan_failed"
        };
        self.repo
            .record_audit_log(AuditLogEntry {
                id: Uuid::new_v4(),
                organization_id: principal.organization_id,
                actor_user_id: Some(principal.user_id),
                action: action.to_string(),
                resource_type: "website".to_string(),
                resource_id: Some(site.id.to_string()),
                detail: serde_json::json!({
                    "scan_id": saved.id,
                    "status": saved.status.as_str(),
                    "http_status": saved.http_status,
                    "detected_sdk": saved.detected_sdk,
                }),
                created_at: now,
            })
            .await?;

        Ok(saved)
    }

    pub async fn list_website_scans(
        &self,
        principal: &PublisherPrincipal,
        website_id: Uuid,
    ) -> Result<Vec<WebsiteScanRecord>, PublisherError> {
        let site = self.get_website(principal, website_id).await?;
        self.repo
            .list_website_scans(principal.organization_id, site.id)
            .await
    }

    pub async fn get_integration_bundle(
        &self,
        principal: &PublisherPrincipal,
        website_id: Uuid,
        base_url: &str,
    ) -> Result<IntegrationBundle, PublisherError> {
        let site = self.get_website(principal, website_id).await?;
        let placements = self
            .repo
            .list_placements(principal.organization_id, site.id)
            .await?;
        Ok(build_integration_bundle(&site, &placements, base_url))
    }

    pub async fn get_integration_diagnostics(
        &self,
        principal: &PublisherPrincipal,
        website_id: Uuid,
    ) -> Result<IntegrationDiagnostics, PublisherError> {
        let site = self.get_website(principal, website_id).await?;
        let placements = self
            .repo
            .list_placements(principal.organization_id, site.id)
            .await?;
        let latest_scan = self
            .repo
            .get_latest_website_scan(principal.organization_id, site.id)
            .await?;
        Ok(build_integration_diagnostics(
            &site,
            &placements,
            latest_scan,
        ))
    }

    pub async fn render_public_sdk_script(
        &self,
        public_site_id: &str,
        base_url: &str,
    ) -> Result<String, PublisherError> {
        let trimmed = public_site_id.trim();
        if trimmed.is_empty() || trimmed.len() > 80 {
            return Err(PublisherError::Validation("invalid public_site_id".into()));
        }
        let site = self
            .repo
            .get_website_by_public_site_id(trimmed)
            .await?
            .ok_or_else(|| PublisherError::NotFound("website configuration not found".into()))?;
        let config_url = format!(
            "{}/api/v1/public/integrations/{}/config",
            base_url.trim_end_matches('/'),
            site.public_site_id
        );
        Ok(render_sdk_loader_js(&site.public_site_id, &config_url))
    }

    pub async fn list_placements(
        &self,
        principal: &PublisherPrincipal,
        website_id: Uuid,
    ) -> Result<Vec<PlacementRecord>, PublisherError> {
        let site = self.get_website(principal, website_id).await?;
        self.repo
            .list_placements(principal.organization_id, site.id)
            .await
    }

    pub async fn create_placement(
        &self,
        principal: &PublisherPrincipal,
        website_id: Uuid,
        input: CreatePlacementInput,
    ) -> Result<PlacementRecord, PublisherError> {
        let site = self.get_website(principal, website_id).await?;
        validate_placement_input(
            &input.name,
            input.format,
            input.width,
            input.height,
            input.responsive,
        )
        .map_err(|e| PublisherError::Validation(e.to_string()))?;

        let now = Utc::now();
        let record = PlacementRecord {
            id: Uuid::new_v4(),
            organization_id: principal.organization_id,
            website_id: site.id,
            name: input.name.trim().to_string(),
            placement_type: input.placement_type,
            format: input.format,
            width: input.width,
            height: input.height,
            responsive: input.responsive,
            status: PlacementStatus::Enabled,
            created_at: now,
            updated_at: now,
        };

        let saved = self.repo.create_placement(record).await?;
        let next_int_status = if site.status == WebsiteStatus::Verified {
            Some(IntegrationStatus::ReadyForSdkIntegration)
        } else {
            None
        };
        self.repo
            .bump_website_config_version(site.id, next_int_status)
            .await?;
        Ok(saved)
    }

    pub async fn update_placement(
        &self,
        principal: &PublisherPrincipal,
        placement_id: Uuid,
        input: UpdatePlacementInput,
    ) -> Result<PlacementRecord, PublisherError> {
        let mut plc = self
            .repo
            .get_placement_by_id(principal.organization_id, placement_id)
            .await?
            .ok_or_else(|| PublisherError::NotFound("placement not found".into()))?;

        // Ensure the parent website also belongs to this publisher.
        let site = self.get_website(principal, plc.website_id).await?;

        if let Some(name) = input.name {
            plc.name = name.trim().to_string();
        }
        if let Some(placement_type) = input.placement_type {
            plc.placement_type = placement_type;
        }
        if let Some(format) = input.format {
            plc.format = format;
        }
        if let Some(width) = input.width {
            plc.width = width;
        }
        if let Some(height) = input.height {
            plc.height = height;
        }
        if let Some(responsive) = input.responsive {
            plc.responsive = responsive;
        }
        if let Some(status) = input.status {
            plc.status = status;
        }

        validate_placement_input(&plc.name, plc.format, plc.width, plc.height, plc.responsive)
            .map_err(|e| PublisherError::Validation(e.to_string()))?;

        plc.updated_at = Utc::now();
        let saved = self.repo.update_placement(plc).await?;

        let all = self
            .repo
            .list_placements(principal.organization_id, site.id)
            .await?;
        let any_enabled = all.iter().any(|p| p.status == PlacementStatus::Enabled);
        let next_int_status = if site.status == WebsiteStatus::Verified {
            Some(if any_enabled {
                IntegrationStatus::ReadyForSdkIntegration
            } else {
                IntegrationStatus::NotConfigured
            })
        } else {
            None
        };
        self.repo
            .bump_website_config_version(site.id, next_int_status)
            .await?;
        Ok(saved)
    }

    pub async fn delete_placement(
        &self,
        principal: &PublisherPrincipal,
        placement_id: Uuid,
    ) -> Result<(), PublisherError> {
        let existing = self
            .repo
            .get_placement_by_id(principal.organization_id, placement_id)
            .await?
            .ok_or_else(|| PublisherError::NotFound("placement not found".into()))?;
        let site = self.get_website(principal, existing.website_id).await?;

        let deleted_wid = self
            .repo
            .delete_placement(principal.organization_id, placement_id)
            .await?;
        if deleted_wid.is_none() {
            return Err(PublisherError::NotFound("placement not found".into()));
        }

        let remaining = self
            .repo
            .list_placements(principal.organization_id, site.id)
            .await?;
        let any_enabled = remaining
            .iter()
            .any(|p| p.status == PlacementStatus::Enabled);
        let next_int_status = if site.status == WebsiteStatus::Verified {
            Some(if any_enabled {
                IntegrationStatus::ReadyForSdkIntegration
            } else {
                IntegrationStatus::NotConfigured
            })
        } else {
            None
        };
        self.repo
            .bump_website_config_version(site.id, next_int_status)
            .await?;
        Ok(())
    }
}
