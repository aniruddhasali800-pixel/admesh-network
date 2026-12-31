//! MongoDB repositories for publisher/user profiles, websites, verification,
//! placements, website scans, audit logs, and business video ads.

use crate::modules::{
    creatives::{AdError, AdStatus, BusinessAdRecord, BusinessAdRepository},
    domains::{DomainChallengeRecord, DomainVerificationStatus, VerificationHistoryEntry},
    placements::PlacementRecord,
    publishers::{
        AuditLogEntry, PublisherError, PublisherProfile, PublisherSettings, PublisherStatus,
        UpdatePublisherProfileInput, repository::PublisherRepository,
    },
    website_scanner::WebsiteScanRecord,
    websites::{IntegrationStatus, WebsiteRecord},
};
use anyhow::Context;
use async_trait::async_trait;
use chrono::Utc;
use mongodb::{
    Client, Collection, Database, IndexModel,
    bson::{Document, doc},
    options::IndexOptions,
};
use serde::{Serialize, de::DeserializeOwned};
use std::collections::BTreeMap;
use uuid::Uuid;

fn map_mongo_err(err: mongodb::error::Error) -> PublisherError {
    PublisherError::Internal(anyhow::Error::new(err))
}

fn map_mongo_ad_err(err: mongodb::error::Error) -> AdError {
    AdError::Internal(anyhow::Error::new(err))
}

fn decode_payload<T: DeserializeOwned>(doc: &Document) -> Result<T, anyhow::Error> {
    let raw = doc
        .get_str("payload_json")
        .context("missing payload_json field in MongoDB document")?;
    serde_json::from_str(raw).context("deserialize payload_json from MongoDB document")
}

fn encode_payload<T: Serialize>(value: &T) -> Result<String, anyhow::Error> {
    serde_json::to_string(value).context("serialize payload_json for MongoDB document")
}

/// Ensures indexes exist on MongoDB collections used by the API.
pub async fn ensure_indexes(db: &Database) -> anyhow::Result<()> {
    let publishers: Collection<Document> = db.collection("publishers");
    publishers
        .create_index(
            IndexModel::builder()
                .keys(doc! { "organization_id": 1 })
                .options(IndexOptions::builder().unique(true).build())
                .build(),
        )
        .await
        .context("create publishers organization_id index")?;

    let websites: Collection<Document> = db.collection("websites");
    websites
        .create_index(
            IndexModel::builder()
                .keys(doc! { "id": 1 })
                .options(IndexOptions::builder().unique(true).build())
                .build(),
        )
        .await
        .context("create websites id index")?;
    websites
        .create_index(
            IndexModel::builder()
                .keys(doc! { "domain": 1 })
                .options(IndexOptions::builder().unique(true).build())
                .build(),
        )
        .await
        .context("create websites domain index")?;
    websites
        .create_index(
            IndexModel::builder()
                .keys(doc! { "public_site_id": 1 })
                .options(IndexOptions::builder().unique(true).build())
                .build(),
        )
        .await
        .context("create websites public_site_id index")?;

    let challenges: Collection<Document> = db.collection("domain_challenges");
    challenges
        .create_index(
            IndexModel::builder()
                .keys(doc! { "website_id": 1 })
                .options(IndexOptions::builder().unique(true).build())
                .build(),
        )
        .await
        .context("create domain_challenges website_id index")?;

    let placements: Collection<Document> = db.collection("placements");
    placements
        .create_index(
            IndexModel::builder()
                .keys(doc! { "organization_id": 1, "website_id": 1 })
                .build(),
        )
        .await
        .context("create placements index")?;

    let scans: Collection<Document> = db.collection("website_scans");
    scans
        .create_index(
            IndexModel::builder()
                .keys(doc! { "organization_id": 1, "website_id": 1, "scanned_at_ms": -1 })
                .build(),
        )
        .await
        .context("create website_scans index")?;

    let ads: Collection<Document> = db.collection("business_ads");
    ads.create_index(
        IndexModel::builder()
            .keys(doc! { "id": 1 })
            .options(IndexOptions::builder().unique(true).build())
            .build(),
    )
    .await
    .context("create business_ads id index")?;
    ads.create_index(
        IndexModel::builder()
            .keys(doc! { "organization_id": 1, "created_at_ms": -1 })
            .build(),
    )
    .await
    .context("create business_ads org index")?;
    ads.create_index(
        IndexModel::builder()
            .keys(doc! { "status": 1, "updated_at_ms": -1 })
            .build(),
    )
    .await
    .context("create business_ads status index")?;

    Ok(())
}

pub fn database_from_client(client: &Client) -> Database {
    let db_name = std::env::var("MONGODB_DATABASE")
        .ok()
        .map(|s| s.trim().to_string())
        .filter(|s| !s.is_empty())
        .unwrap_or_else(|| "admesh_network".to_string());
    client.database(&db_name)
}

/// MongoDB-backed implementation of `PublisherRepository`.
#[derive(Clone)]
pub struct MongoPublisherRepository {
    db: Database,
}

impl MongoPublisherRepository {
    pub fn new(db: Database) -> Self {
        Self { db }
    }

    fn publishers(&self) -> Collection<Document> {
        self.db.collection("publishers")
    }
    fn websites(&self) -> Collection<Document> {
        self.db.collection("websites")
    }
    fn challenges(&self) -> Collection<Document> {
        self.db.collection("domain_challenges")
    }
    fn history(&self) -> Collection<Document> {
        self.db.collection("domain_verification_history")
    }
    fn placements(&self) -> Collection<Document> {
        self.db.collection("placements")
    }
    fn audit_logs(&self) -> Collection<Document> {
        self.db.collection("audit_logs")
    }
    fn scans(&self) -> Collection<Document> {
        self.db.collection("website_scans")
    }

    async fn collect_docs<T: DeserializeOwned>(
        &self,
        coll: Collection<Document>,
        filter: Document,
    ) -> Result<Vec<T>, PublisherError> {
        let mut cursor = coll.find(filter).await.map_err(map_mongo_err)?;
        let mut out = Vec::new();
        while cursor.advance().await.map_err(map_mongo_err)? {
            let doc = cursor.deserialize_current().map_err(map_mongo_err)?;
            out.push(decode_payload(&doc).map_err(PublisherError::Internal)?);
        }
        Ok(out)
    }
}

#[async_trait]
impl PublisherRepository for MongoPublisherRepository {
    async fn ensure_publisher_for_org(
        &self,
        organization_id: Uuid,
        default_display_name: &str,
        default_email: Option<&str>,
    ) -> Result<PublisherProfile, PublisherError> {
        if let Some(existing) = self.get_publisher_by_org(organization_id).await? {
            return Ok(existing);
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
        let payload_json = encode_payload(&created).map_err(PublisherError::Internal)?;
        let doc = doc! {
            "id": created.id.to_string(),
            "organization_id": organization_id.to_string(),
            "updated_at_ms": now.timestamp_millis(),
            "payload_json": payload_json,
        };
        match self.publishers().insert_one(doc).await {
            Ok(_) => Ok(created),
            Err(_) => {
                // Handle concurrent creation by re-reading.
                self.get_publisher_by_org(organization_id)
                    .await?
                    .ok_or_else(|| {
                        PublisherError::Internal(anyhow::anyhow!(
                            "failed to load publisher profile after concurrent insert"
                        ))
                    })
            }
        }
    }

    async fn get_publisher_by_org(
        &self,
        organization_id: Uuid,
    ) -> Result<Option<PublisherProfile>, PublisherError> {
        let doc = self
            .publishers()
            .find_one(doc! { "organization_id": organization_id.to_string() })
            .await
            .map_err(map_mongo_err)?;
        doc.as_ref()
            .map(decode_payload)
            .transpose()
            .map_err(PublisherError::Internal)
    }

    async fn update_publisher_profile(
        &self,
        organization_id: Uuid,
        input: UpdatePublisherProfileInput,
    ) -> Result<PublisherProfile, PublisherError> {
        let mut profile = self
            .get_publisher_by_org(organization_id)
            .await?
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

        let payload_json = encode_payload(&profile).map_err(PublisherError::Internal)?;
        self.publishers()
            .replace_one(
                doc! { "organization_id": organization_id.to_string() },
                doc! {
                    "id": profile.id.to_string(),
                    "organization_id": organization_id.to_string(),
                    "updated_at_ms": profile.updated_at.timestamp_millis(),
                    "payload_json": payload_json,
                },
            )
            .await
            .map_err(map_mongo_err)?;

        Ok(profile)
    }

    async fn list_websites(
        &self,
        publisher_id: Uuid,
    ) -> Result<Vec<WebsiteRecord>, PublisherError> {
        let mut list: Vec<WebsiteRecord> = self
            .collect_docs(
                self.websites(),
                doc! { "publisher_id": publisher_id.to_string() },
            )
            .await?;
        list.sort_by_key(|a| std::cmp::Reverse(a.created_at));
        Ok(list)
    }

    async fn get_website_by_id(
        &self,
        publisher_id: Uuid,
        website_id: Uuid,
    ) -> Result<Option<WebsiteRecord>, PublisherError> {
        let doc = self
            .websites()
            .find_one(doc! {
                "id": website_id.to_string(),
                "publisher_id": publisher_id.to_string(),
            })
            .await
            .map_err(map_mongo_err)?;
        doc.as_ref()
            .map(decode_payload)
            .transpose()
            .map_err(PublisherError::Internal)
    }

    async fn get_website_by_public_site_id(
        &self,
        public_site_id: &str,
    ) -> Result<Option<WebsiteRecord>, PublisherError> {
        let doc = self
            .websites()
            .find_one(doc! { "public_site_id": public_site_id })
            .await
            .map_err(map_mongo_err)?;
        doc.as_ref()
            .map(decode_payload)
            .transpose()
            .map_err(PublisherError::Internal)
    }

    async fn create_website(
        &self,
        website: WebsiteRecord,
    ) -> Result<WebsiteRecord, PublisherError> {
        let dup = self
            .websites()
            .find_one(doc! {
                "$or": [
                    { "domain": &website.domain },
                    { "canonical_url": &website.canonical_url },
                ]
            })
            .await
            .map_err(map_mongo_err)?;
        if dup.is_some() {
            return Err(PublisherError::Conflict(format!(
                "domain '{}' is already registered",
                website.domain
            )));
        }

        let payload_json = encode_payload(&website).map_err(PublisherError::Internal)?;
        self.websites()
            .insert_one(doc! {
                "id": website.id.to_string(),
                "public_site_id": &website.public_site_id,
                "organization_id": website.organization_id.to_string(),
                "publisher_id": website.publisher_id.to_string(),
                "domain": &website.domain,
                "canonical_url": &website.canonical_url,
                "created_at_ms": website.created_at.timestamp_millis(),
                "payload_json": payload_json,
            })
            .await
            .map_err(|_| {
                PublisherError::Conflict(format!(
                    "domain '{}' is already registered",
                    website.domain
                ))
            })?;
        Ok(website)
    }

    async fn update_website(
        &self,
        website: WebsiteRecord,
    ) -> Result<WebsiteRecord, PublisherError> {
        let dup = self
            .websites()
            .find_one(doc! {
                "id": { "$ne": website.id.to_string() },
                "$or": [
                    { "domain": &website.domain },
                    { "canonical_url": &website.canonical_url },
                ]
            })
            .await
            .map_err(map_mongo_err)?;
        if dup.is_some() {
            return Err(PublisherError::Conflict(format!(
                "domain '{}' is already registered",
                website.domain
            )));
        }

        let payload_json = encode_payload(&website).map_err(PublisherError::Internal)?;
        let res = self
            .websites()
            .replace_one(
                doc! {
                    "id": website.id.to_string(),
                    "publisher_id": website.publisher_id.to_string(),
                },
                doc! {
                    "id": website.id.to_string(),
                    "public_site_id": &website.public_site_id,
                    "organization_id": website.organization_id.to_string(),
                    "publisher_id": website.publisher_id.to_string(),
                    "domain": &website.domain,
                    "canonical_url": &website.canonical_url,
                    "created_at_ms": website.created_at.timestamp_millis(),
                    "payload_json": payload_json,
                },
            )
            .await
            .map_err(map_mongo_err)?;
        if res.matched_count == 0 {
            return Err(PublisherError::NotFound("website not found".into()));
        }
        Ok(website)
    }

    async fn delete_website(
        &self,
        publisher_id: Uuid,
        website_id: Uuid,
    ) -> Result<bool, PublisherError> {
        let res = self
            .websites()
            .delete_one(doc! {
                "id": website_id.to_string(),
                "publisher_id": publisher_id.to_string(),
            })
            .await
            .map_err(map_mongo_err)?;
        if res.deleted_count == 0 {
            return Ok(false);
        }

        let wid = website_id.to_string();
        let _ = self
            .challenges()
            .delete_many(doc! { "website_id": &wid })
            .await;
        let _ = self
            .history()
            .delete_many(doc! { "website_id": &wid })
            .await;
        let _ = self
            .placements()
            .delete_many(doc! { "website_id": &wid })
            .await;
        let _ = self.scans().delete_many(doc! { "website_id": &wid }).await;
        Ok(true)
    }

    async fn upsert_domain_challenge(
        &self,
        challenge: DomainChallengeRecord,
    ) -> Result<DomainChallengeRecord, PublisherError> {
        let taken = self
            .challenges()
            .find_one(doc! {
                "website_id": { "$ne": challenge.website_id.to_string() },
                "hostname": &challenge.hostname,
                "status": DomainVerificationStatus::Verified.as_str(),
            })
            .await
            .map_err(map_mongo_err)?;
        if taken.is_some() {
            return Err(PublisherError::Conflict(format!(
                "hostname '{}' is already verified by another website",
                challenge.hostname
            )));
        }

        let payload_json = encode_payload(&challenge).map_err(PublisherError::Internal)?;
        let replacement = doc! {
            "id": challenge.id.to_string(),
            "website_id": challenge.website_id.to_string(),
            "hostname": &challenge.hostname,
            "status": challenge.status.as_str(),
            "payload_json": payload_json,
        };
        let exists = self
            .challenges()
            .find_one(doc! { "website_id": challenge.website_id.to_string() })
            .await
            .map_err(map_mongo_err)?;
        if exists.is_some() {
            self.challenges()
                .replace_one(
                    doc! { "website_id": challenge.website_id.to_string() },
                    replacement,
                )
                .await
                .map_err(map_mongo_err)?;
        } else {
            self.challenges()
                .insert_one(replacement)
                .await
                .map_err(map_mongo_err)?;
        }
        Ok(challenge)
    }

    async fn get_domain_challenge(
        &self,
        website_id: Uuid,
    ) -> Result<Option<DomainChallengeRecord>, PublisherError> {
        let doc = self
            .challenges()
            .find_one(doc! { "website_id": website_id.to_string() })
            .await
            .map_err(map_mongo_err)?;
        doc.as_ref()
            .map(decode_payload)
            .transpose()
            .map_err(PublisherError::Internal)
    }

    async fn record_verification_history(
        &self,
        entry: VerificationHistoryEntry,
    ) -> Result<(), PublisherError> {
        let payload_json = encode_payload(&entry).map_err(PublisherError::Internal)?;
        self.history()
            .insert_one(doc! {
                "id": entry.id.to_string(),
                "website_id": entry.website_id.to_string(),
                "checked_at_ms": entry.checked_at.timestamp_millis(),
                "payload_json": payload_json,
            })
            .await
            .map_err(map_mongo_err)?;
        Ok(())
    }

    async fn list_verification_history(
        &self,
        website_id: Uuid,
    ) -> Result<Vec<VerificationHistoryEntry>, PublisherError> {
        let mut items: Vec<VerificationHistoryEntry> = self
            .collect_docs(
                self.history(),
                doc! { "website_id": website_id.to_string() },
            )
            .await?;
        items.sort_by_key(|a| std::cmp::Reverse(a.checked_at));
        items.truncate(25);
        Ok(items)
    }

    async fn list_placements(
        &self,
        organization_id: Uuid,
        website_id: Uuid,
    ) -> Result<Vec<PlacementRecord>, PublisherError> {
        let mut items: Vec<PlacementRecord> = self
            .collect_docs(
                self.placements(),
                doc! {
                    "organization_id": organization_id.to_string(),
                    "website_id": website_id.to_string(),
                },
            )
            .await?;
        items.sort_by_key(|a| std::cmp::Reverse(a.created_at));
        Ok(items)
    }

    async fn get_placement_by_id(
        &self,
        organization_id: Uuid,
        placement_id: Uuid,
    ) -> Result<Option<PlacementRecord>, PublisherError> {
        let doc = self
            .placements()
            .find_one(doc! {
                "id": placement_id.to_string(),
                "organization_id": organization_id.to_string(),
            })
            .await
            .map_err(map_mongo_err)?;
        doc.as_ref()
            .map(decode_payload)
            .transpose()
            .map_err(PublisherError::Internal)
    }

    async fn create_placement(
        &self,
        placement: PlacementRecord,
    ) -> Result<PlacementRecord, PublisherError> {
        let payload_json = encode_payload(&placement).map_err(PublisherError::Internal)?;
        self.placements()
            .insert_one(doc! {
                "id": placement.id.to_string(),
                "organization_id": placement.organization_id.to_string(),
                "website_id": placement.website_id.to_string(),
                "created_at_ms": placement.created_at.timestamp_millis(),
                "payload_json": payload_json,
            })
            .await
            .map_err(map_mongo_err)?;
        Ok(placement)
    }

    async fn update_placement(
        &self,
        placement: PlacementRecord,
    ) -> Result<PlacementRecord, PublisherError> {
        let payload_json = encode_payload(&placement).map_err(PublisherError::Internal)?;
        let res = self
            .placements()
            .replace_one(
                doc! {
                    "id": placement.id.to_string(),
                    "organization_id": placement.organization_id.to_string(),
                },
                doc! {
                    "id": placement.id.to_string(),
                    "organization_id": placement.organization_id.to_string(),
                    "website_id": placement.website_id.to_string(),
                    "created_at_ms": placement.created_at.timestamp_millis(),
                    "payload_json": payload_json,
                },
            )
            .await
            .map_err(map_mongo_err)?;
        if res.matched_count == 0 {
            return Err(PublisherError::NotFound("placement not found".into()));
        }
        Ok(placement)
    }

    async fn delete_placement(
        &self,
        organization_id: Uuid,
        placement_id: Uuid,
    ) -> Result<Option<Uuid>, PublisherError> {
        let existing = self
            .get_placement_by_id(organization_id, placement_id)
            .await?;
        let Some(plc) = existing else {
            return Ok(None);
        };
        self.placements()
            .delete_one(doc! {
                "id": placement_id.to_string(),
                "organization_id": organization_id.to_string(),
            })
            .await
            .map_err(map_mongo_err)?;
        Ok(Some(plc.website_id))
    }

    async fn bump_website_config_version(
        &self,
        website_id: Uuid,
        integration_status: Option<IntegrationStatus>,
    ) -> Result<(), PublisherError> {
        let doc = self
            .websites()
            .find_one(doc! { "id": website_id.to_string() })
            .await
            .map_err(map_mongo_err)?;
        let Some(found) = doc else {
            return Ok(());
        };
        let mut site: WebsiteRecord = decode_payload(&found).map_err(PublisherError::Internal)?;
        site.config_version += 1;
        if let Some(status) = integration_status {
            site.integration_status = status;
        }
        site.updated_at = Utc::now();
        let payload_json = encode_payload(&site).map_err(PublisherError::Internal)?;
        self.websites()
            .replace_one(
                doc! { "id": site.id.to_string() },
                doc! {
                    "id": site.id.to_string(),
                    "public_site_id": &site.public_site_id,
                    "organization_id": site.organization_id.to_string(),
                    "publisher_id": site.publisher_id.to_string(),
                    "domain": &site.domain,
                    "canonical_url": &site.canonical_url,
                    "created_at_ms": site.created_at.timestamp_millis(),
                    "payload_json": payload_json,
                },
            )
            .await
            .map_err(map_mongo_err)?;
        Ok(())
    }

    async fn record_audit_log(&self, entry: AuditLogEntry) -> Result<(), PublisherError> {
        let payload_json = encode_payload(&entry).map_err(PublisherError::Internal)?;
        self.audit_logs()
            .insert_one(doc! {
                "id": entry.id.to_string(),
                "organization_id": entry.organization_id.to_string(),
                "created_at_ms": entry.created_at.timestamp_millis(),
                "payload_json": payload_json,
            })
            .await
            .map_err(map_mongo_err)?;
        Ok(())
    }

    async fn list_audit_logs(
        &self,
        organization_id: Uuid,
    ) -> Result<Vec<AuditLogEntry>, PublisherError> {
        let mut items: Vec<AuditLogEntry> = self
            .collect_docs(
                self.audit_logs(),
                doc! { "organization_id": organization_id.to_string() },
            )
            .await?;
        items.sort_by_key(|a| std::cmp::Reverse(a.created_at));
        items.truncate(50);
        Ok(items)
    }

    async fn create_website_scan(
        &self,
        scan: WebsiteScanRecord,
    ) -> Result<WebsiteScanRecord, PublisherError> {
        let payload_json = encode_payload(&scan).map_err(PublisherError::Internal)?;
        self.scans()
            .insert_one(doc! {
                "id": scan.id.to_string(),
                "organization_id": scan.organization_id.to_string(),
                "website_id": scan.website_id.to_string(),
                "scanned_at_ms": scan.scanned_at.timestamp_millis(),
                "payload_json": payload_json,
            })
            .await
            .map_err(map_mongo_err)?;
        Ok(scan)
    }

    async fn list_website_scans(
        &self,
        organization_id: Uuid,
        website_id: Uuid,
    ) -> Result<Vec<WebsiteScanRecord>, PublisherError> {
        let mut items: Vec<WebsiteScanRecord> = self
            .collect_docs(
                self.scans(),
                doc! {
                    "organization_id": organization_id.to_string(),
                    "website_id": website_id.to_string(),
                },
            )
            .await?;
        items.sort_by_key(|a| std::cmp::Reverse(a.scanned_at));
        items.truncate(25);
        Ok(items)
    }

    async fn get_latest_website_scan(
        &self,
        organization_id: Uuid,
        website_id: Uuid,
    ) -> Result<Option<WebsiteScanRecord>, PublisherError> {
        let mut items = self.list_website_scans(organization_id, website_id).await?;
        Ok(items.drain(..).next())
    }
}

/// MongoDB-backed implementation of `BusinessAdRepository`.
#[derive(Clone)]
pub struct MongoBusinessAdRepository {
    db: Database,
}

impl MongoBusinessAdRepository {
    pub fn new(db: Database) -> Self {
        Self { db }
    }

    fn ads(&self) -> Collection<Document> {
        self.db.collection("business_ads")
    }

    fn decode_ad_doc(doc: &Document) -> Result<BusinessAdRecord, AdError> {
        let mut record: BusinessAdRecord = decode_payload(doc).map_err(AdError::Internal)?;
        if let Ok(key) = doc.get_str("video_storage_key") {
            record.video_storage_key = Some(key.to_string());
        }
        if let Ok(sha_json) = doc.get_str("video_sha256_json")
            && let Ok(bytes) = serde_json::from_str::<Vec<u8>>(sha_json)
        {
            record.video_sha256 = Some(bytes);
        }
        Ok(record)
    }

    async fn collect_ads(&self, filter: Document) -> Result<Vec<BusinessAdRecord>, AdError> {
        let mut cursor = self.ads().find(filter).await.map_err(map_mongo_ad_err)?;
        let mut out = Vec::new();
        while cursor.advance().await.map_err(map_mongo_ad_err)? {
            let doc = cursor.deserialize_current().map_err(map_mongo_ad_err)?;
            out.push(Self::decode_ad_doc(&doc)?);
        }
        Ok(out)
    }

    fn to_doc(record: &BusinessAdRecord) -> Result<Document, AdError> {
        let payload_json = encode_payload(record).map_err(AdError::Internal)?;
        let mut doc = doc! {
            "id": record.id.to_string(),
            "organization_id": record.organization_id.to_string(),
            "status": record.status.as_str(),
            "has_video": record.video_storage_key.is_some(),
            "created_at_ms": record.created_at.timestamp_millis(),
            "updated_at_ms": record.updated_at.timestamp_millis(),
            "payload_json": payload_json,
        };
        if let Some(ref key) = record.video_storage_key {
            doc.insert("video_storage_key", key.as_str());
        }
        if let Some(ref sha) = record.video_sha256 {
            let sha_json = encode_payload(sha).map_err(AdError::Internal)?;
            doc.insert("video_sha256_json", sha_json);
        }
        Ok(doc)
    }
}

#[async_trait]
impl BusinessAdRepository for MongoBusinessAdRepository {
    async fn list_ads(&self, organization_id: Uuid) -> Result<Vec<BusinessAdRecord>, AdError> {
        let mut items = self
            .collect_ads(doc! { "organization_id": organization_id.to_string() })
            .await?;
        items.sort_by_key(|a| std::cmp::Reverse(a.created_at));
        Ok(items)
    }

    async fn get_ad(
        &self,
        organization_id: Uuid,
        ad_id: Uuid,
    ) -> Result<Option<BusinessAdRecord>, AdError> {
        let doc = self
            .ads()
            .find_one(doc! {
                "id": ad_id.to_string(),
                "organization_id": organization_id.to_string(),
            })
            .await
            .map_err(map_mongo_ad_err)?;
        doc.as_ref().map(Self::decode_ad_doc).transpose()
    }

    async fn get_public_ad(&self, ad_id: Uuid) -> Result<Option<BusinessAdRecord>, AdError> {
        let doc = self
            .ads()
            .find_one(doc! { "id": ad_id.to_string() })
            .await
            .map_err(map_mongo_ad_err)?;
        doc.as_ref().map(Self::decode_ad_doc).transpose()
    }

    async fn list_active_public_ads(&self) -> Result<Vec<BusinessAdRecord>, AdError> {
        let mut items = self
            .collect_ads(doc! {
                "status": AdStatus::Active.as_str(),
                "has_video": true,
            })
            .await?;
        items.sort_by_key(|a| std::cmp::Reverse(a.updated_at));
        items.truncate(25);
        Ok(items)
    }

    async fn create_ad(&self, record: BusinessAdRecord) -> Result<BusinessAdRecord, AdError> {
        let doc = Self::to_doc(&record)?;
        self.ads().insert_one(doc).await.map_err(map_mongo_ad_err)?;
        Ok(record)
    }

    async fn update_ad(&self, record: BusinessAdRecord) -> Result<BusinessAdRecord, AdError> {
        let doc = Self::to_doc(&record)?;
        let res = self
            .ads()
            .replace_one(
                doc! {
                    "id": record.id.to_string(),
                    "organization_id": record.organization_id.to_string(),
                },
                doc,
            )
            .await
            .map_err(map_mongo_ad_err)?;
        if res.matched_count == 0 {
            return Err(AdError::NotFound("ad not found".into()));
        }
        Ok(record)
    }

    async fn delete_ad(
        &self,
        organization_id: Uuid,
        ad_id: Uuid,
    ) -> Result<Option<BusinessAdRecord>, AdError> {
        let existing = self.get_ad(organization_id, ad_id).await?;
        let Some(ad) = existing else {
            return Ok(None);
        };
        self.ads()
            .delete_one(doc! {
                "id": ad_id.to_string(),
                "organization_id": organization_id.to_string(),
            })
            .await
            .map_err(map_mongo_ad_err)?;
        Ok(Some(ad))
    }
}

/// Checks if a MongoDB client connection should be opened based on config or env.
pub fn should_connect_mongodb(config_enabled: bool) -> bool {
    if config_enabled {
        return true;
    }
    std::env::var("MONGODB_URI")
        .ok()
        .is_some_and(|v| !v.trim().is_empty())
}

pub fn describe_storage_backend(postgres: bool, mongodb: bool) -> BTreeMap<&'static str, bool> {
    BTreeMap::from([("postgres", postgres), ("mongodb", mongodb)])
}
