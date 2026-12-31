use crate::modules::{
    domains::{
        DomainChallengeRecord, DomainVerificationStatus, VerificationHistoryEntry,
        VerificationMethod,
    },
    placements::{AdFormat, PlacementRecord, PlacementStatus, PlacementType},
    publishers::{
        AuditLogEntry, PublisherError, PublisherProfile, PublisherSettings, PublisherStatus,
        UpdatePublisherProfileInput,
    },
    website_scanner::{ScanFinding, ScanStatus, WebsiteScanRecord},
    websites::{IntegrationStatus, WebsiteRecord, WebsiteStatus},
};
use anyhow::Context;
use async_trait::async_trait;
use chrono::{DateTime, Utc};
use sqlx::{PgPool, Row};
use std::{collections::HashMap, sync::Arc};
use tokio::sync::RwLock;
use uuid::Uuid;

#[async_trait]
pub trait PublisherRepository: Send + Sync {
    async fn ensure_publisher_for_org(
        &self,
        organization_id: Uuid,
        default_display_name: &str,
        default_email: Option<&str>,
    ) -> Result<PublisherProfile, PublisherError>;

    async fn get_publisher_by_org(
        &self,
        organization_id: Uuid,
    ) -> Result<Option<PublisherProfile>, PublisherError>;

    async fn update_publisher_profile(
        &self,
        organization_id: Uuid,
        input: UpdatePublisherProfileInput,
    ) -> Result<PublisherProfile, PublisherError>;

    async fn list_websites(&self, publisher_id: Uuid)
    -> Result<Vec<WebsiteRecord>, PublisherError>;

    async fn get_website_by_id(
        &self,
        publisher_id: Uuid,
        website_id: Uuid,
    ) -> Result<Option<WebsiteRecord>, PublisherError>;

    async fn get_website_by_public_site_id(
        &self,
        public_site_id: &str,
    ) -> Result<Option<WebsiteRecord>, PublisherError>;

    async fn create_website(&self, website: WebsiteRecord)
    -> Result<WebsiteRecord, PublisherError>;

    async fn update_website(&self, website: WebsiteRecord)
    -> Result<WebsiteRecord, PublisherError>;

    async fn delete_website(
        &self,
        publisher_id: Uuid,
        website_id: Uuid,
    ) -> Result<bool, PublisherError>;

    async fn upsert_domain_challenge(
        &self,
        challenge: DomainChallengeRecord,
    ) -> Result<DomainChallengeRecord, PublisherError>;

    async fn get_domain_challenge(
        &self,
        website_id: Uuid,
    ) -> Result<Option<DomainChallengeRecord>, PublisherError>;

    async fn record_verification_history(
        &self,
        entry: VerificationHistoryEntry,
    ) -> Result<(), PublisherError>;

    async fn list_verification_history(
        &self,
        website_id: Uuid,
    ) -> Result<Vec<VerificationHistoryEntry>, PublisherError>;

    async fn list_placements(
        &self,
        organization_id: Uuid,
        website_id: Uuid,
    ) -> Result<Vec<PlacementRecord>, PublisherError>;

    async fn get_placement_by_id(
        &self,
        organization_id: Uuid,
        placement_id: Uuid,
    ) -> Result<Option<PlacementRecord>, PublisherError>;

    async fn create_placement(
        &self,
        placement: PlacementRecord,
    ) -> Result<PlacementRecord, PublisherError>;

    async fn update_placement(
        &self,
        placement: PlacementRecord,
    ) -> Result<PlacementRecord, PublisherError>;

    async fn delete_placement(
        &self,
        organization_id: Uuid,
        placement_id: Uuid,
    ) -> Result<Option<Uuid>, PublisherError>;

    async fn bump_website_config_version(
        &self,
        website_id: Uuid,
        integration_status: Option<IntegrationStatus>,
    ) -> Result<(), PublisherError>;

    async fn record_audit_log(&self, entry: AuditLogEntry) -> Result<(), PublisherError>;

    async fn list_audit_logs(
        &self,
        organization_id: Uuid,
    ) -> Result<Vec<AuditLogEntry>, PublisherError>;

    async fn create_website_scan(
        &self,
        scan: WebsiteScanRecord,
    ) -> Result<WebsiteScanRecord, PublisherError>;

    async fn list_website_scans(
        &self,
        organization_id: Uuid,
        website_id: Uuid,
    ) -> Result<Vec<WebsiteScanRecord>, PublisherError>;

    async fn get_latest_website_scan(
        &self,
        organization_id: Uuid,
        website_id: Uuid,
    ) -> Result<Option<WebsiteScanRecord>, PublisherError>;
}

#[derive(Default)]
struct MemoryState {
    publishers_by_org: HashMap<Uuid, PublisherProfile>,
    websites: HashMap<Uuid, WebsiteRecord>,
    challenges_by_website: HashMap<Uuid, DomainChallengeRecord>,
    history_by_website: HashMap<Uuid, Vec<VerificationHistoryEntry>>,
    placements: HashMap<Uuid, PlacementRecord>,
    audit_logs: Vec<AuditLogEntry>,
    scans_by_website: HashMap<Uuid, Vec<WebsiteScanRecord>>,
}

/// Thread-safe in-memory repository used when PostgreSQL is disabled (config/app.json default) and in unit/API tests.
#[derive(Clone, Default)]
pub struct InMemoryPublisherRepository {
    state: Arc<RwLock<MemoryState>>,
}

impl InMemoryPublisherRepository {
    pub fn new() -> Self {
        Self::default()
    }
}

#[async_trait]
impl PublisherRepository for InMemoryPublisherRepository {
    async fn ensure_publisher_for_org(
        &self,
        organization_id: Uuid,
        default_display_name: &str,
        default_email: Option<&str>,
    ) -> Result<PublisherProfile, PublisherError> {
        let mut guard = self.state.write().await;
        if let Some(existing) = guard.publishers_by_org.get(&organization_id) {
            return Ok(existing.clone());
        }
        let now = Utc::now();
        let created = PublisherProfile {
            id: Uuid::new_v4(),
            organization_id,
            display_name: default_display_name.to_string(),
            contact_email: default_email.map(ToString::to_string),
            country: String::new(),
            status: PublisherStatus::PendingReview,
            settings: PublisherSettings::default(),
            created_at: now,
            updated_at: now,
        };
        guard
            .publishers_by_org
            .insert(organization_id, created.clone());
        Ok(created)
    }

    async fn get_publisher_by_org(
        &self,
        organization_id: Uuid,
    ) -> Result<Option<PublisherProfile>, PublisherError> {
        let guard = self.state.read().await;
        Ok(guard.publishers_by_org.get(&organization_id).cloned())
    }

    async fn update_publisher_profile(
        &self,
        organization_id: Uuid,
        input: UpdatePublisherProfileInput,
    ) -> Result<PublisherProfile, PublisherError> {
        let mut guard = self.state.write().await;
        let profile = guard
            .publishers_by_org
            .get_mut(&organization_id)
            .ok_or_else(|| PublisherError::NotFound("publisher profile not found".into()))?;

        if let Some(name) = input.display_name {
            profile.display_name = name;
        }
        if let Some(email) = input.contact_email {
            profile.contact_email = email;
        }
        if let Some(country) = input.country {
            profile.country = country;
        }
        if let Some(status) = input.status {
            profile.status = status;
        }
        if let Some(settings) = input.settings {
            profile.settings = settings;
        }
        profile.updated_at = Utc::now();
        Ok(profile.clone())
    }

    async fn list_websites(
        &self,
        publisher_id: Uuid,
    ) -> Result<Vec<WebsiteRecord>, PublisherError> {
        let guard = self.state.read().await;
        let mut list: Vec<WebsiteRecord> = guard
            .websites
            .values()
            .filter(|w| w.publisher_id == publisher_id)
            .cloned()
            .collect();
        list.sort_by_key(|a| std::cmp::Reverse(a.created_at));
        Ok(list)
    }

    async fn get_website_by_id(
        &self,
        publisher_id: Uuid,
        website_id: Uuid,
    ) -> Result<Option<WebsiteRecord>, PublisherError> {
        let guard = self.state.read().await;
        Ok(guard
            .websites
            .get(&website_id)
            .filter(|w| w.publisher_id == publisher_id)
            .cloned())
    }

    async fn get_website_by_public_site_id(
        &self,
        public_site_id: &str,
    ) -> Result<Option<WebsiteRecord>, PublisherError> {
        let guard = self.state.read().await;
        Ok(guard
            .websites
            .values()
            .find(|w| w.public_site_id == public_site_id)
            .cloned())
    }

    async fn create_website(
        &self,
        website: WebsiteRecord,
    ) -> Result<WebsiteRecord, PublisherError> {
        let mut guard = self.state.write().await;
        let duplicate = guard
            .websites
            .values()
            .any(|w| w.domain == website.domain || w.canonical_url == website.canonical_url);
        if duplicate {
            return Err(PublisherError::Conflict(format!(
                "domain '{}' is already registered",
                website.domain
            )));
        }
        guard.websites.insert(website.id, website.clone());
        Ok(website)
    }

    async fn update_website(
        &self,
        website: WebsiteRecord,
    ) -> Result<WebsiteRecord, PublisherError> {
        let mut guard = self.state.write().await;
        let duplicate = guard.websites.values().any(|w| {
            w.id != website.id
                && (w.domain == website.domain || w.canonical_url == website.canonical_url)
        });
        if duplicate {
            return Err(PublisherError::Conflict(format!(
                "domain '{}' is already registered",
                website.domain
            )));
        }
        guard.websites.insert(website.id, website.clone());
        Ok(website)
    }

    async fn delete_website(
        &self,
        publisher_id: Uuid,
        website_id: Uuid,
    ) -> Result<bool, PublisherError> {
        let mut guard = self.state.write().await;
        let owned = guard
            .websites
            .get(&website_id)
            .is_some_and(|w| w.publisher_id == publisher_id);
        if !owned {
            return Ok(false);
        }
        guard.websites.remove(&website_id);
        guard.challenges_by_website.remove(&website_id);
        guard.history_by_website.remove(&website_id);
        guard.placements.retain(|_, p| p.website_id != website_id);
        guard.scans_by_website.remove(&website_id);
        Ok(true)
    }

    async fn upsert_domain_challenge(
        &self,
        challenge: DomainChallengeRecord,
    ) -> Result<DomainChallengeRecord, PublisherError> {
        let mut guard = self.state.write().await;
        // Enforce hostname uniqueness across other websites.
        let taken = guard.challenges_by_website.values().any(|c| {
            c.website_id != challenge.website_id
                && c.hostname == challenge.hostname
                && c.status == DomainVerificationStatus::Verified
        });
        if taken {
            return Err(PublisherError::Conflict(format!(
                "hostname '{}' is already verified by another website",
                challenge.hostname
            )));
        }
        guard
            .challenges_by_website
            .insert(challenge.website_id, challenge.clone());
        Ok(challenge)
    }

    async fn get_domain_challenge(
        &self,
        website_id: Uuid,
    ) -> Result<Option<DomainChallengeRecord>, PublisherError> {
        let guard = self.state.read().await;
        Ok(guard.challenges_by_website.get(&website_id).cloned())
    }

    async fn record_verification_history(
        &self,
        entry: VerificationHistoryEntry,
    ) -> Result<(), PublisherError> {
        let mut guard = self.state.write().await;
        guard
            .history_by_website
            .entry(entry.website_id)
            .or_default()
            .insert(0, entry);
        Ok(())
    }

    async fn list_verification_history(
        &self,
        website_id: Uuid,
    ) -> Result<Vec<VerificationHistoryEntry>, PublisherError> {
        let guard = self.state.read().await;
        Ok(guard
            .history_by_website
            .get(&website_id)
            .cloned()
            .unwrap_or_default())
    }

    async fn list_placements(
        &self,
        organization_id: Uuid,
        website_id: Uuid,
    ) -> Result<Vec<PlacementRecord>, PublisherError> {
        let guard = self.state.read().await;
        let mut list: Vec<PlacementRecord> = guard
            .placements
            .values()
            .filter(|p| p.organization_id == organization_id && p.website_id == website_id)
            .cloned()
            .collect();
        list.sort_by_key(|a| std::cmp::Reverse(a.created_at));
        Ok(list)
    }

    async fn get_placement_by_id(
        &self,
        organization_id: Uuid,
        placement_id: Uuid,
    ) -> Result<Option<PlacementRecord>, PublisherError> {
        let guard = self.state.read().await;
        Ok(guard
            .placements
            .get(&placement_id)
            .filter(|p| p.organization_id == organization_id)
            .cloned())
    }

    async fn create_placement(
        &self,
        placement: PlacementRecord,
    ) -> Result<PlacementRecord, PublisherError> {
        let mut guard = self.state.write().await;
        guard.placements.insert(placement.id, placement.clone());
        Ok(placement)
    }

    async fn update_placement(
        &self,
        placement: PlacementRecord,
    ) -> Result<PlacementRecord, PublisherError> {
        let mut guard = self.state.write().await;
        guard.placements.insert(placement.id, placement.clone());
        Ok(placement)
    }

    async fn delete_placement(
        &self,
        organization_id: Uuid,
        placement_id: Uuid,
    ) -> Result<Option<Uuid>, PublisherError> {
        let mut guard = self.state.write().await;
        let website_id = guard
            .placements
            .get(&placement_id)
            .filter(|p| p.organization_id == organization_id)
            .map(|p| p.website_id);
        if website_id.is_some() {
            guard.placements.remove(&placement_id);
        }
        Ok(website_id)
    }

    async fn bump_website_config_version(
        &self,
        website_id: Uuid,
        integration_status: Option<IntegrationStatus>,
    ) -> Result<(), PublisherError> {
        let mut guard = self.state.write().await;
        if let Some(site) = guard.websites.get_mut(&website_id) {
            site.config_version += 1;
            if let Some(status) = integration_status {
                site.integration_status = status;
            }
            site.updated_at = Utc::now();
        }
        Ok(())
    }

    async fn record_audit_log(&self, entry: AuditLogEntry) -> Result<(), PublisherError> {
        let mut guard = self.state.write().await;
        guard.audit_logs.insert(0, entry);
        Ok(())
    }

    async fn list_audit_logs(
        &self,
        organization_id: Uuid,
    ) -> Result<Vec<AuditLogEntry>, PublisherError> {
        let guard = self.state.read().await;
        Ok(guard
            .audit_logs
            .iter()
            .filter(|e| e.organization_id == organization_id)
            .cloned()
            .collect())
    }

    async fn create_website_scan(
        &self,
        scan: WebsiteScanRecord,
    ) -> Result<WebsiteScanRecord, PublisherError> {
        let mut guard = self.state.write().await;
        guard
            .scans_by_website
            .entry(scan.website_id)
            .or_default()
            .insert(0, scan.clone());
        Ok(scan)
    }

    async fn list_website_scans(
        &self,
        organization_id: Uuid,
        website_id: Uuid,
    ) -> Result<Vec<WebsiteScanRecord>, PublisherError> {
        let guard = self.state.read().await;
        Ok(guard
            .scans_by_website
            .get(&website_id)
            .map(|list| {
                list.iter()
                    .filter(|s| s.organization_id == organization_id)
                    .cloned()
                    .collect()
            })
            .unwrap_or_default())
    }

    async fn get_latest_website_scan(
        &self,
        organization_id: Uuid,
        website_id: Uuid,
    ) -> Result<Option<WebsiteScanRecord>, PublisherError> {
        let guard = self.state.read().await;
        Ok(guard.scans_by_website.get(&website_id).and_then(|list| {
            list.iter()
                .find(|s| s.organization_id == organization_id)
                .cloned()
        }))
    }
}

/// PostgreSQL-backed publisher repository targeting migrations 0001..0028.
pub struct PostgresPublisherRepository {
    pool: PgPool,
}

impl PostgresPublisherRepository {
    pub fn new(pool: PgPool) -> Self {
        Self { pool }
    }

    fn map_sqlx_err(err: sqlx::Error) -> PublisherError {
        if let sqlx::Error::Database(db_err) = &err
            && db_err.is_unique_violation()
        {
            return PublisherError::Conflict("duplicate publisher or domain record".into());
        }
        PublisherError::Internal(anyhow::Error::new(err))
    }

    fn row_to_publisher(row: &sqlx::postgres::PgRow) -> Result<PublisherProfile, PublisherError> {
        let settings_val: serde_json::Value =
            row.try_get("settings").map_err(Self::map_sqlx_err)?;
        let settings: PublisherSettings = serde_json::from_value(settings_val).unwrap_or_default();
        let status_raw: String = row.try_get("status").map_err(Self::map_sqlx_err)?;
        Ok(PublisherProfile {
            id: row.try_get("id").map_err(Self::map_sqlx_err)?,
            organization_id: row.try_get("organization_id").map_err(Self::map_sqlx_err)?,
            display_name: row.try_get("display_name").map_err(Self::map_sqlx_err)?,
            contact_email: row.try_get("contact_email").map_err(Self::map_sqlx_err)?,
            country: row.try_get("country").map_err(Self::map_sqlx_err)?,
            status: PublisherStatus::from_db_str(&status_raw),
            settings,
            created_at: row.try_get("created_at").map_err(Self::map_sqlx_err)?,
            updated_at: row.try_get("updated_at").map_err(Self::map_sqlx_err)?,
        })
    }

    fn row_to_website(row: &sqlx::postgres::PgRow) -> Result<WebsiteRecord, PublisherError> {
        let canonical_url: String = row.try_get("canonical_url").map_err(Self::map_sqlx_err)?;
        let domain = canonical_url
            .trim_start_matches("https://")
            .trim_start_matches("http://")
            .to_string();
        let status_raw: String = row.try_get("status").map_err(Self::map_sqlx_err)?;
        let int_raw: String = row
            .try_get("integration_status")
            .map_err(Self::map_sqlx_err)?;
        Ok(WebsiteRecord {
            id: row.try_get("id").map_err(Self::map_sqlx_err)?,
            public_site_id: row.try_get("public_site_id").map_err(Self::map_sqlx_err)?,
            organization_id: row.try_get("organization_id").map_err(Self::map_sqlx_err)?,
            publisher_id: row.try_get("publisher_id").map_err(Self::map_sqlx_err)?,
            name: row.try_get("name").map_err(Self::map_sqlx_err)?,
            domain,
            canonical_url,
            category: row.try_get("category").map_err(Self::map_sqlx_err)?,
            description: row.try_get("description").map_err(Self::map_sqlx_err)?,
            country: row.try_get("country").map_err(Self::map_sqlx_err)?,
            language: row.try_get("language").map_err(Self::map_sqlx_err)?,
            status: WebsiteStatus::from_db_str(&status_raw),
            integration_status: IntegrationStatus::from_db_str(&int_raw),
            config_version: row.try_get("config_version").map_err(Self::map_sqlx_err)?,
            created_at: row.try_get("created_at").map_err(Self::map_sqlx_err)?,
            updated_at: row.try_get("updated_at").map_err(Self::map_sqlx_err)?,
        })
    }

    fn row_to_domain(row: &sqlx::postgres::PgRow) -> Result<DomainChallengeRecord, PublisherError> {
        let method_raw: String = row
            .try_get("verification_method")
            .map_err(Self::map_sqlx_err)?;
        let status_raw: String = row.try_get("status").map_err(Self::map_sqlx_err)?;
        Ok(DomainChallengeRecord {
            id: row.try_get("id").map_err(Self::map_sqlx_err)?,
            website_id: row.try_get("website_id").map_err(Self::map_sqlx_err)?,
            hostname: row.try_get("hostname").map_err(Self::map_sqlx_err)?,
            method: VerificationMethod::from_db_str(&method_raw)
                .map_err(PublisherError::Internal)?,
            challenge_hash: row.try_get("challenge_hash").map_err(Self::map_sqlx_err)?,
            status: DomainVerificationStatus::from_db_str(&status_raw),
            expires_at: row.try_get("expires_at").map_err(Self::map_sqlx_err)?,
            verified_at: row.try_get("verified_at").map_err(Self::map_sqlx_err)?,
            last_checked_at: row.try_get("last_checked_at").map_err(Self::map_sqlx_err)?,
            last_error: row.try_get("last_error").map_err(Self::map_sqlx_err)?,
            created_at: row.try_get("created_at").map_err(Self::map_sqlx_err)?,
            updated_at: row.try_get("updated_at").map_err(Self::map_sqlx_err)?,
        })
    }

    fn row_to_placement(row: &sqlx::postgres::PgRow) -> Result<PlacementRecord, PublisherError> {
        let format_raw: String = row.try_get("format").map_err(Self::map_sqlx_err)?;
        let type_raw: String = row.try_get("placement_type").map_err(Self::map_sqlx_err)?;
        let status_raw: String = row.try_get("status").map_err(Self::map_sqlx_err)?;
        Ok(PlacementRecord {
            id: row.try_get("id").map_err(Self::map_sqlx_err)?,
            organization_id: row.try_get("organization_id").map_err(Self::map_sqlx_err)?,
            website_id: row.try_get("website_id").map_err(Self::map_sqlx_err)?,
            name: row.try_get("name").map_err(Self::map_sqlx_err)?,
            placement_type: PlacementType::from_db_str(&type_raw),
            format: AdFormat::from_str_strict(&format_raw).map_err(PublisherError::Internal)?,
            width: row.try_get("width").map_err(Self::map_sqlx_err)?,
            height: row.try_get("height").map_err(Self::map_sqlx_err)?,
            responsive: row.try_get("responsive").map_err(Self::map_sqlx_err)?,
            status: PlacementStatus::from_db_str(&status_raw),
            created_at: row.try_get("created_at").map_err(Self::map_sqlx_err)?,
            updated_at: row.try_get("updated_at").map_err(Self::map_sqlx_err)?,
        })
    }
}

#[async_trait]
impl PublisherRepository for PostgresPublisherRepository {
    async fn ensure_publisher_for_org(
        &self,
        organization_id: Uuid,
        default_display_name: &str,
        default_email: Option<&str>,
    ) -> Result<PublisherProfile, PublisherError> {
        if let Some(existing) = self.get_publisher_by_org(organization_id).await? {
            return Ok(existing);
        }

        // Ensure an organization row exists for the tenant if running against a fresh DB.
        let clerk_org_id = format!("org_{organization_id}");
        sqlx::query(
            "INSERT INTO organizations (id, clerk_organization_id, name) VALUES ($1, $2, $3) ON CONFLICT (id) DO NOTHING",
        )
        .bind(organization_id)
        .bind(clerk_org_id)
        .bind(default_display_name)
        .execute(&self.pool)
        .await
        .map_err(Self::map_sqlx_err)?;

        let row = sqlx::query(
            "INSERT INTO publishers (organization_id, display_name, contact_email)
             VALUES ($1, $2, $3)
             ON CONFLICT (organization_id) DO UPDATE SET updated_at = publishers.updated_at
             RETURNING id, organization_id, display_name, contact_email, country, status, settings, created_at, updated_at",
        )
        .bind(organization_id)
        .bind(default_display_name)
        .bind(default_email)
        .fetch_one(&self.pool)
        .await
        .map_err(Self::map_sqlx_err)?;

        Self::row_to_publisher(&row)
    }

    async fn get_publisher_by_org(
        &self,
        organization_id: Uuid,
    ) -> Result<Option<PublisherProfile>, PublisherError> {
        let row = sqlx::query(
            "SELECT id, organization_id, display_name, contact_email, country, status, settings, created_at, updated_at
             FROM publishers WHERE organization_id = $1",
        )
        .bind(organization_id)
        .fetch_optional(&self.pool)
        .await
        .map_err(Self::map_sqlx_err)?;

        row.as_ref().map(Self::row_to_publisher).transpose()
    }

    async fn update_publisher_profile(
        &self,
        organization_id: Uuid,
        input: UpdatePublisherProfileInput,
    ) -> Result<PublisherProfile, PublisherError> {
        let current = self
            .get_publisher_by_org(organization_id)
            .await?
            .ok_or_else(|| PublisherError::NotFound("publisher profile not found".into()))?;

        let display_name = input.display_name.unwrap_or(current.display_name);
        let contact_email = input.contact_email.unwrap_or(current.contact_email);
        let country = input.country.unwrap_or(current.country);
        let status = input.status.unwrap_or(current.status);
        let settings = input.settings.unwrap_or(current.settings);
        let settings_json = serde_json::to_value(settings)
            .context("serialize publisher settings")
            .map_err(PublisherError::Internal)?;

        let row = sqlx::query(
            "UPDATE publishers
             SET display_name = $2, contact_email = $3, country = $4, status = $5, settings = $6, updated_at = now()
             WHERE organization_id = $1
             RETURNING id, organization_id, display_name, contact_email, country, status, settings, created_at, updated_at",
        )
        .bind(organization_id)
        .bind(display_name)
        .bind(contact_email)
        .bind(country)
        .bind(status.as_str())
        .bind(settings_json)
        .fetch_one(&self.pool)
        .await
        .map_err(Self::map_sqlx_err)?;

        Self::row_to_publisher(&row)
    }

    async fn list_websites(
        &self,
        publisher_id: Uuid,
    ) -> Result<Vec<WebsiteRecord>, PublisherError> {
        let rows = sqlx::query(
            "SELECT id, public_site_id, organization_id, publisher_id, name, canonical_url, category, description, country, language, status, integration_status, config_version, created_at, updated_at
             FROM websites WHERE publisher_id = $1 ORDER BY created_at DESC",
        )
        .bind(publisher_id)
        .fetch_all(&self.pool)
        .await
        .map_err(Self::map_sqlx_err)?;

        rows.iter().map(Self::row_to_website).collect()
    }

    async fn get_website_by_id(
        &self,
        publisher_id: Uuid,
        website_id: Uuid,
    ) -> Result<Option<WebsiteRecord>, PublisherError> {
        let row = sqlx::query(
            "SELECT id, public_site_id, organization_id, publisher_id, name, canonical_url, category, description, country, language, status, integration_status, config_version, created_at, updated_at
             FROM websites WHERE id = $1 AND publisher_id = $2",
        )
        .bind(website_id)
        .bind(publisher_id)
        .fetch_optional(&self.pool)
        .await
        .map_err(Self::map_sqlx_err)?;

        row.as_ref().map(Self::row_to_website).transpose()
    }

    async fn get_website_by_public_site_id(
        &self,
        public_site_id: &str,
    ) -> Result<Option<WebsiteRecord>, PublisherError> {
        let row = sqlx::query(
            "SELECT id, public_site_id, organization_id, publisher_id, name, canonical_url, category, description, country, language, status, integration_status, config_version, created_at, updated_at
             FROM websites WHERE public_site_id = $1",
        )
        .bind(public_site_id)
        .fetch_optional(&self.pool)
        .await
        .map_err(Self::map_sqlx_err)?;

        row.as_ref().map(Self::row_to_website).transpose()
    }

    async fn create_website(
        &self,
        website: WebsiteRecord,
    ) -> Result<WebsiteRecord, PublisherError> {
        let row = sqlx::query(
            "INSERT INTO websites (id, public_site_id, organization_id, publisher_id, name, canonical_url, category, description, country, language, status, integration_status, config_version, created_at, updated_at)
             VALUES ($1, $2, $3, $4, $5, $6, $7, $8, $9, $10, $11, $12, $13, $14, $15)
             RETURNING id, public_site_id, organization_id, publisher_id, name, canonical_url, category, description, country, language, status, integration_status, config_version, created_at, updated_at",
        )
        .bind(website.id)
        .bind(website.public_site_id)
        .bind(website.organization_id)
        .bind(website.publisher_id)
        .bind(website.name)
        .bind(website.canonical_url)
        .bind(website.category)
        .bind(website.description)
        .bind(website.country)
        .bind(website.language)
        .bind(website.status.as_str())
        .bind(website.integration_status.as_str())
        .bind(website.config_version)
        .bind(website.created_at)
        .bind(website.updated_at)
        .fetch_one(&self.pool)
        .await
        .map_err(Self::map_sqlx_err)?;

        Self::row_to_website(&row)
    }

    async fn update_website(
        &self,
        website: WebsiteRecord,
    ) -> Result<WebsiteRecord, PublisherError> {
        let row = sqlx::query(
            "UPDATE websites
             SET name = $3, canonical_url = $4, category = $5, description = $6, country = $7, language = $8, status = $9, integration_status = $10, config_version = $11, updated_at = now()
             WHERE id = $1 AND publisher_id = $2
             RETURNING id, public_site_id, organization_id, publisher_id, name, canonical_url, category, description, country, language, status, integration_status, config_version, created_at, updated_at",
        )
        .bind(website.id)
        .bind(website.publisher_id)
        .bind(website.name)
        .bind(website.canonical_url)
        .bind(website.category)
        .bind(website.description)
        .bind(website.country)
        .bind(website.language)
        .bind(website.status.as_str())
        .bind(website.integration_status.as_str())
        .bind(website.config_version)
        .fetch_optional(&self.pool)
        .await
        .map_err(Self::map_sqlx_err)?
        .ok_or_else(|| PublisherError::NotFound("website not found".into()))?;

        Self::row_to_website(&row)
    }

    async fn delete_website(
        &self,
        publisher_id: Uuid,
        website_id: Uuid,
    ) -> Result<bool, PublisherError> {
        let mut tx = self.pool.begin().await.map_err(Self::map_sqlx_err)?;
        let owner_check = sqlx::query("SELECT 1 FROM websites WHERE id = $1 AND publisher_id = $2")
            .bind(website_id)
            .bind(publisher_id)
            .fetch_optional(&mut *tx)
            .await
            .map_err(Self::map_sqlx_err)?;
        if owner_check.is_none() {
            return Ok(false);
        }

        sqlx::query("DELETE FROM placements WHERE website_id = $1")
            .bind(website_id)
            .execute(&mut *tx)
            .await
            .map_err(Self::map_sqlx_err)?;
        sqlx::query("DELETE FROM domains WHERE website_id = $1")
            .bind(website_id)
            .execute(&mut *tx)
            .await
            .map_err(Self::map_sqlx_err)?;
        sqlx::query("DELETE FROM websites WHERE id = $1 AND publisher_id = $2")
            .bind(website_id)
            .bind(publisher_id)
            .execute(&mut *tx)
            .await
            .map_err(Self::map_sqlx_err)?;

        tx.commit().await.map_err(Self::map_sqlx_err)?;
        Ok(true)
    }

    async fn upsert_domain_challenge(
        &self,
        challenge: DomainChallengeRecord,
    ) -> Result<DomainChallengeRecord, PublisherError> {
        let row = sqlx::query(
            "INSERT INTO domains (id, website_id, hostname, verification_method, challenge_hash, verified_at, status, expires_at, last_checked_at, last_error, created_at, updated_at)
             VALUES ($1, $2, $3, $4, $5, $6, $7, $8, $9, $10, $11, $12)
             ON CONFLICT (hostname) DO UPDATE SET
               verification_method = EXCLUDED.verification_method,
               challenge_hash = EXCLUDED.challenge_hash,
               verified_at = EXCLUDED.verified_at,
               status = EXCLUDED.status,
               expires_at = EXCLUDED.expires_at,
               last_checked_at = EXCLUDED.last_checked_at,
               last_error = EXCLUDED.last_error,
               updated_at = now()
             WHERE domains.website_id = EXCLUDED.website_id
             RETURNING id, website_id, hostname, verification_method, challenge_hash, verified_at, status, expires_at, last_checked_at, last_error, created_at, updated_at",
        )
        .bind(challenge.id)
        .bind(challenge.website_id)
        .bind(challenge.hostname)
        .bind(challenge.method.as_str())
        .bind(challenge.challenge_hash)
        .bind(challenge.verified_at)
        .bind(challenge.status.as_str())
        .bind(challenge.expires_at)
        .bind(challenge.last_checked_at)
        .bind(challenge.last_error)
        .bind(challenge.created_at)
        .bind(challenge.updated_at)
        .fetch_optional(&self.pool)
        .await
        .map_err(Self::map_sqlx_err)?
        .ok_or_else(|| PublisherError::Conflict("hostname is already claimed by another website".into()))?;

        Self::row_to_domain(&row)
    }

    async fn get_domain_challenge(
        &self,
        website_id: Uuid,
    ) -> Result<Option<DomainChallengeRecord>, PublisherError> {
        let row = sqlx::query(
            "SELECT id, website_id, hostname, verification_method, challenge_hash, verified_at, status, expires_at, last_checked_at, last_error, created_at, updated_at
             FROM domains WHERE website_id = $1 ORDER BY created_at DESC LIMIT 1",
        )
        .bind(website_id)
        .fetch_optional(&self.pool)
        .await
        .map_err(Self::map_sqlx_err)?;

        row.as_ref().map(Self::row_to_domain).transpose()
    }

    async fn record_verification_history(
        &self,
        entry: VerificationHistoryEntry,
    ) -> Result<(), PublisherError> {
        sqlx::query(
            "INSERT INTO domain_verification_history (id, domain_id, website_id, method, outcome, detail, checked_at)
             VALUES ($1, $2, $3, $4, $5, $6, $7)",
        )
        .bind(entry.id)
        .bind(entry.domain_id)
        .bind(entry.website_id)
        .bind(entry.method.as_str())
        .bind(entry.outcome)
        .bind(entry.detail)
        .bind(entry.checked_at)
        .execute(&self.pool)
        .await
        .map_err(Self::map_sqlx_err)?;
        Ok(())
    }

    async fn list_verification_history(
        &self,
        website_id: Uuid,
    ) -> Result<Vec<VerificationHistoryEntry>, PublisherError> {
        let rows = sqlx::query(
            "SELECT id, domain_id, website_id, method, outcome, detail, checked_at
             FROM domain_verification_history WHERE website_id = $1 ORDER BY checked_at DESC LIMIT 25",
        )
        .bind(website_id)
        .fetch_all(&self.pool)
        .await
        .map_err(Self::map_sqlx_err)?;

        rows.into_iter()
            .map(|r| {
                let method_raw: String = r.try_get("method").map_err(Self::map_sqlx_err)?;
                let checked_at: DateTime<Utc> =
                    r.try_get("checked_at").map_err(Self::map_sqlx_err)?;
                Ok(VerificationHistoryEntry {
                    id: r.try_get("id").map_err(Self::map_sqlx_err)?,
                    domain_id: r.try_get("domain_id").map_err(Self::map_sqlx_err)?,
                    website_id: r.try_get("website_id").map_err(Self::map_sqlx_err)?,
                    method: VerificationMethod::from_db_str(&method_raw)
                        .map_err(PublisherError::Internal)?,
                    outcome: r.try_get("outcome").map_err(Self::map_sqlx_err)?,
                    detail: r.try_get("detail").map_err(Self::map_sqlx_err)?,
                    checked_at,
                })
            })
            .collect()
    }

    async fn list_placements(
        &self,
        organization_id: Uuid,
        website_id: Uuid,
    ) -> Result<Vec<PlacementRecord>, PublisherError> {
        let rows = sqlx::query(
            "SELECT id, organization_id, website_id, name, placement_type, format, width, height, responsive, status, created_at, updated_at
             FROM placements WHERE organization_id = $1 AND website_id = $2 ORDER BY created_at DESC",
        )
        .bind(organization_id)
        .bind(website_id)
        .fetch_all(&self.pool)
        .await
        .map_err(Self::map_sqlx_err)?;

        rows.iter().map(Self::row_to_placement).collect()
    }

    async fn get_placement_by_id(
        &self,
        organization_id: Uuid,
        placement_id: Uuid,
    ) -> Result<Option<PlacementRecord>, PublisherError> {
        let row = sqlx::query(
            "SELECT id, organization_id, website_id, name, placement_type, format, width, height, responsive, status, created_at, updated_at
             FROM placements WHERE id = $1 AND organization_id = $2",
        )
        .bind(placement_id)
        .bind(organization_id)
        .fetch_optional(&self.pool)
        .await
        .map_err(Self::map_sqlx_err)?;

        row.as_ref().map(Self::row_to_placement).transpose()
    }

    async fn create_placement(
        &self,
        placement: PlacementRecord,
    ) -> Result<PlacementRecord, PublisherError> {
        let row = sqlx::query(
            "INSERT INTO placements (id, organization_id, website_id, name, placement_type, format, width, height, responsive, status, created_at, updated_at)
             VALUES ($1, $2, $3, $4, $5, $6, $7, $8, $9, $10, $11, $12)
             RETURNING id, organization_id, website_id, name, placement_type, format, width, height, responsive, status, created_at, updated_at",
        )
        .bind(placement.id)
        .bind(placement.organization_id)
        .bind(placement.website_id)
        .bind(placement.name)
        .bind(placement.placement_type.as_str())
        .bind(placement.format.as_str())
        .bind(placement.width)
        .bind(placement.height)
        .bind(placement.responsive)
        .bind(placement.status.as_str())
        .bind(placement.created_at)
        .bind(placement.updated_at)
        .fetch_one(&self.pool)
        .await
        .map_err(Self::map_sqlx_err)?;

        Self::row_to_placement(&row)
    }

    async fn update_placement(
        &self,
        placement: PlacementRecord,
    ) -> Result<PlacementRecord, PublisherError> {
        let row = sqlx::query(
            "UPDATE placements
             SET name = $3, placement_type = $4, format = $5, width = $6, height = $7, responsive = $8, status = $9, updated_at = now()
             WHERE id = $1 AND organization_id = $2
             RETURNING id, organization_id, website_id, name, placement_type, format, width, height, responsive, status, created_at, updated_at",
        )
        .bind(placement.id)
        .bind(placement.organization_id)
        .bind(placement.name)
        .bind(placement.placement_type.as_str())
        .bind(placement.format.as_str())
        .bind(placement.width)
        .bind(placement.height)
        .bind(placement.responsive)
        .bind(placement.status.as_str())
        .fetch_optional(&self.pool)
        .await
        .map_err(Self::map_sqlx_err)?
        .ok_or_else(|| PublisherError::NotFound("placement not found".into()))?;

        Self::row_to_placement(&row)
    }

    async fn delete_placement(
        &self,
        organization_id: Uuid,
        placement_id: Uuid,
    ) -> Result<Option<Uuid>, PublisherError> {
        let row = sqlx::query(
            "DELETE FROM placements WHERE id = $1 AND organization_id = $2 RETURNING website_id",
        )
        .bind(placement_id)
        .bind(organization_id)
        .fetch_optional(&self.pool)
        .await
        .map_err(Self::map_sqlx_err)?;

        match row {
            Some(r) => {
                let wid: Option<Uuid> = r.try_get("website_id").map_err(Self::map_sqlx_err)?;
                Ok(wid)
            }
            None => Ok(None),
        }
    }

    async fn bump_website_config_version(
        &self,
        website_id: Uuid,
        integration_status: Option<IntegrationStatus>,
    ) -> Result<(), PublisherError> {
        if let Some(status) = integration_status {
            sqlx::query(
                "UPDATE websites SET config_version = config_version + 1, integration_status = $2, updated_at = now() WHERE id = $1",
            )
            .bind(website_id)
            .bind(status.as_str())
            .execute(&self.pool)
            .await
            .map_err(Self::map_sqlx_err)?;
        } else {
            sqlx::query(
                "UPDATE websites SET config_version = config_version + 1, updated_at = now() WHERE id = $1",
            )
            .bind(website_id)
            .execute(&self.pool)
            .await
            .map_err(Self::map_sqlx_err)?;
        }
        Ok(())
    }

    async fn record_audit_log(&self, entry: AuditLogEntry) -> Result<(), PublisherError> {
        let mut detail = entry.detail;
        if let (Some(actor_id), Some(obj)) = (entry.actor_user_id, detail.as_object_mut()) {
            obj.entry("actor_user_id".to_string())
                .or_insert_with(|| serde_json::Value::String(actor_id.to_string()));
        }
        sqlx::query(
            "INSERT INTO audit_logs (id, organization_id, actor_user_id, action, resource_type, resource_id, detail, created_at)
             VALUES ($1, $2, NULL, $3, $4, $5, $6, $7)",
        )
        .bind(entry.id)
        .bind(entry.organization_id)
        .bind(entry.action)
        .bind(entry.resource_type)
        .bind(entry.resource_id)
        .bind(detail)
        .bind(entry.created_at)
        .execute(&self.pool)
        .await
        .map_err(Self::map_sqlx_err)?;
        Ok(())
    }

    async fn list_audit_logs(
        &self,
        organization_id: Uuid,
    ) -> Result<Vec<AuditLogEntry>, PublisherError> {
        let rows = sqlx::query(
            "SELECT id, organization_id, actor_user_id, action, resource_type, resource_id, detail, created_at
             FROM audit_logs WHERE organization_id = $1 ORDER BY created_at DESC LIMIT 50",
        )
        .bind(organization_id)
        .fetch_all(&self.pool)
        .await
        .map_err(Self::map_sqlx_err)?;

        rows.into_iter()
            .map(|r| {
                Ok(AuditLogEntry {
                    id: r.try_get("id").map_err(Self::map_sqlx_err)?,
                    organization_id: r.try_get("organization_id").map_err(Self::map_sqlx_err)?,
                    actor_user_id: r.try_get("actor_user_id").map_err(Self::map_sqlx_err)?,
                    action: r.try_get("action").map_err(Self::map_sqlx_err)?,
                    resource_type: r.try_get("resource_type").map_err(Self::map_sqlx_err)?,
                    resource_id: r.try_get("resource_id").map_err(Self::map_sqlx_err)?,
                    detail: r.try_get("detail").map_err(Self::map_sqlx_err)?,
                    created_at: r.try_get("created_at").map_err(Self::map_sqlx_err)?,
                })
            })
            .collect()
    }

    async fn create_website_scan(
        &self,
        scan: WebsiteScanRecord,
    ) -> Result<WebsiteScanRecord, PublisherError> {
        let placements_json = serde_json::to_value(&scan.detected_placement_ids)
            .context("serialize detected_placement_ids")
            .map_err(PublisherError::Internal)?;
        let categories_json = serde_json::to_value(&scan.detected_categories)
            .context("serialize detected_categories")
            .map_err(PublisherError::Internal)?;
        let findings_json = serde_json::to_value(&scan.findings)
            .context("serialize scan findings")
            .map_err(PublisherError::Internal)?;

        let row = sqlx::query(
            "INSERT INTO website_scans (
                id, organization_id, website_id, target_url, status, http_status,
                content_type, page_title, meta_description, language, has_https,
                has_csp_header, detected_sdk, detected_placement_ids, detected_categories,
                findings, error_message, scanned_at, created_at
             ) VALUES (
                $1, $2, $3, $4, $5, $6,
                $7, $8, $9, $10, $11,
                $12, $13, $14, $15,
                $16, $17, $18, $19
             )
             RETURNING id, organization_id, website_id, target_url, status, http_status,
                content_type, page_title, meta_description, language, has_https,
                has_csp_header, detected_sdk, detected_placement_ids, detected_categories,
                findings, error_message, scanned_at, created_at",
        )
        .bind(scan.id)
        .bind(scan.organization_id)
        .bind(scan.website_id)
        .bind(scan.target_url)
        .bind(scan.status.as_str())
        .bind(scan.http_status)
        .bind(scan.content_type)
        .bind(scan.page_title)
        .bind(scan.meta_description)
        .bind(scan.language)
        .bind(scan.has_https)
        .bind(scan.has_csp_header)
        .bind(scan.detected_sdk)
        .bind(placements_json)
        .bind(categories_json)
        .bind(findings_json)
        .bind(scan.error_message)
        .bind(scan.scanned_at)
        .bind(scan.created_at)
        .fetch_one(&self.pool)
        .await
        .map_err(Self::map_sqlx_err)?;

        Self::row_to_scan(&row)
    }

    async fn list_website_scans(
        &self,
        organization_id: Uuid,
        website_id: Uuid,
    ) -> Result<Vec<WebsiteScanRecord>, PublisherError> {
        let rows = sqlx::query(
            "SELECT id, organization_id, website_id, target_url, status, http_status,
                content_type, page_title, meta_description, language, has_https,
                has_csp_header, detected_sdk, detected_placement_ids, detected_categories,
                findings, error_message, scanned_at, created_at
             FROM website_scans
             WHERE organization_id = $1 AND website_id = $2
             ORDER BY scanned_at DESC LIMIT 25",
        )
        .bind(organization_id)
        .bind(website_id)
        .fetch_all(&self.pool)
        .await
        .map_err(Self::map_sqlx_err)?;

        rows.iter().map(Self::row_to_scan).collect()
    }

    async fn get_latest_website_scan(
        &self,
        organization_id: Uuid,
        website_id: Uuid,
    ) -> Result<Option<WebsiteScanRecord>, PublisherError> {
        let row = sqlx::query(
            "SELECT id, organization_id, website_id, target_url, status, http_status,
                content_type, page_title, meta_description, language, has_https,
                has_csp_header, detected_sdk, detected_placement_ids, detected_categories,
                findings, error_message, scanned_at, created_at
             FROM website_scans
             WHERE organization_id = $1 AND website_id = $2
             ORDER BY scanned_at DESC LIMIT 1",
        )
        .bind(organization_id)
        .bind(website_id)
        .fetch_optional(&self.pool)
        .await
        .map_err(Self::map_sqlx_err)?;

        row.as_ref().map(Self::row_to_scan).transpose()
    }
}

impl PostgresPublisherRepository {
    fn row_to_scan(row: &sqlx::postgres::PgRow) -> Result<WebsiteScanRecord, PublisherError> {
        let status_raw: String = row.try_get("status").map_err(Self::map_sqlx_err)?;
        let placements_val: serde_json::Value = row
            .try_get("detected_placement_ids")
            .map_err(Self::map_sqlx_err)?;
        let categories_val: serde_json::Value = row
            .try_get("detected_categories")
            .map_err(Self::map_sqlx_err)?;
        let findings_val: serde_json::Value =
            row.try_get("findings").map_err(Self::map_sqlx_err)?;

        let detected_placement_ids: Vec<String> =
            serde_json::from_value(placements_val).unwrap_or_default();
        let detected_categories: Vec<String> =
            serde_json::from_value(categories_val).unwrap_or_default();
        let findings: Vec<ScanFinding> = serde_json::from_value(findings_val).unwrap_or_default();

        Ok(WebsiteScanRecord {
            id: row.try_get("id").map_err(Self::map_sqlx_err)?,
            organization_id: row.try_get("organization_id").map_err(Self::map_sqlx_err)?,
            website_id: row.try_get("website_id").map_err(Self::map_sqlx_err)?,
            target_url: row.try_get("target_url").map_err(Self::map_sqlx_err)?,
            status: ScanStatus::from_db_str(&status_raw),
            http_status: row.try_get("http_status").map_err(Self::map_sqlx_err)?,
            content_type: row.try_get("content_type").map_err(Self::map_sqlx_err)?,
            page_title: row.try_get("page_title").map_err(Self::map_sqlx_err)?,
            meta_description: row
                .try_get("meta_description")
                .map_err(Self::map_sqlx_err)?,
            language: row.try_get("language").map_err(Self::map_sqlx_err)?,
            has_https: row.try_get("has_https").map_err(Self::map_sqlx_err)?,
            has_csp_header: row.try_get("has_csp_header").map_err(Self::map_sqlx_err)?,
            detected_sdk: row.try_get("detected_sdk").map_err(Self::map_sqlx_err)?,
            detected_placement_ids,
            detected_categories,
            findings,
            error_message: row.try_get("error_message").map_err(Self::map_sqlx_err)?,
            scanned_at: row.try_get("scanned_at").map_err(Self::map_sqlx_err)?,
            created_at: row.try_get("created_at").map_err(Self::map_sqlx_err)?,
        })
    }
}
