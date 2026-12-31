use crate::{
    api::extractors::{DefaultPublisherAuthorizer, PublisherAuthorizer},
    config::AppConfig,
    infrastructure::mongodb::{
        MongoBusinessAdRepository, MongoPublisherRepository, database_from_client, ensure_indexes,
        should_connect_mongodb,
    },
    modules::{
        creatives::{
            AdVideoStorage, BusinessAdRepository, BusinessAdService, InMemoryAdVideoStorage,
            InMemoryBusinessAdRepository, LocalDiskAdVideoStorage, PostgresBusinessAdRepository,
        },
        publishers::{
            repository::{
                InMemoryPublisherRepository, PostgresPublisherRepository, PublisherRepository,
            },
            service::PublisherService,
        },
    },
};
use anyhow::{Context, Result};
use mongodb::Client as MongoClient;
use redis::aio::ConnectionManager;
use sqlx::PgPool;
use std::{collections::BTreeMap, env, sync::Arc};

#[derive(Clone)]
pub struct AppState {
    pub config: AppConfig,
    pub postgres: Option<PgPool>,
    pub mongodb: Option<MongoClient>,
    pub redis: Option<ConnectionManager>,
    pub publisher_service: PublisherService,
    pub publisher_authorizer: Arc<dyn PublisherAuthorizer>,
    pub ad_service: BusinessAdService,
}

impl AppState {
    pub async fn connect(config: AppConfig) -> Result<Self> {
        let postgres = if config.infrastructure.postgres {
            let url = env::var("DATABASE_URL")
                .context("DATABASE_URL required when postgres is enabled")?;
            Some(PgPool::connect(&url).await.context("connect PostgreSQL")?)
        } else {
            None
        };
        let mongodb = if should_connect_mongodb(config.infrastructure.mongodb) {
            let uri =
                env::var("MONGODB_URI").context("MONGODB_URI required when mongodb is enabled")?;
            let client = MongoClient::with_uri_str(uri)
                .await
                .context("connect MongoDB")?;
            let db = database_from_client(&client);
            // Run index setup in the background so startup binds $PORT promptly on Render
            // even if Atlas takes a moment to respond or needs IP allowlist updates.
            tokio::spawn(async move {
                if let Err(err) = ensure_indexes(&db).await {
                    tracing::warn!(error = %err, "MongoDB ensure_indexes failed during startup");
                }
            });
            Some(client)
        } else {
            None
        };
        let redis = if config.infrastructure.redis {
            let uri = env::var("REDIS_URL").context("REDIS_URL required when redis is enabled")?;
            let client = redis::Client::open(uri).context("parse Redis URL")?;
            Some(
                ConnectionManager::new(client)
                    .await
                    .context("connect Redis")?,
            )
        } else {
            None
        };

        let repo: Arc<dyn PublisherRepository> = if let Some(pool) = &postgres {
            Arc::new(PostgresPublisherRepository::new(pool.clone()))
        } else if let Some(client) = &mongodb {
            Arc::new(MongoPublisherRepository::new(database_from_client(client)))
        } else {
            Arc::new(InMemoryPublisherRepository::new())
        };
        let ad_repo: Arc<dyn BusinessAdRepository> = if let Some(pool) = &postgres {
            Arc::new(PostgresBusinessAdRepository::new(pool.clone()))
        } else if let Some(client) = &mongodb {
            Arc::new(MongoBusinessAdRepository::new(database_from_client(client)))
        } else {
            Arc::new(InMemoryBusinessAdRepository::new())
        };
        let ad_storage: Arc<dyn AdVideoStorage> = Arc::new(LocalDiskAdVideoStorage::from_env());

        Ok(Self {
            config,
            postgres,
            mongodb,
            redis,
            publisher_service: PublisherService::new(repo),
            publisher_authorizer: Arc::new(DefaultPublisherAuthorizer::from_env()),
            ad_service: BusinessAdService::new(ad_repo, ad_storage),
        })
    }

    pub fn for_testing(
        publisher_service: PublisherService,
        publisher_authorizer: Arc<dyn PublisherAuthorizer>,
    ) -> Self {
        let ad_repo: Arc<dyn BusinessAdRepository> = Arc::new(InMemoryBusinessAdRepository::new());
        let ad_storage: Arc<dyn AdVideoStorage> = Arc::new(InMemoryAdVideoStorage::default());
        Self {
            config: AppConfig {
                service_name: "ad-network-backend-test".to_string(),
                host: "127.0.0.1".to_string(),
                port: 0,
                log_json: false,
                infrastructure: Default::default(),
            },
            postgres: None,
            mongodb: None,
            redis: None,
            publisher_service,
            publisher_authorizer,
            ad_service: BusinessAdService::new(ad_repo, ad_storage),
        }
    }

    pub async fn readiness(&self) -> BTreeMap<&'static str, bool> {
        let mut result = BTreeMap::from([("application", true)]);
        if let Some(pool) = &self.postgres {
            result.insert(
                "postgres",
                sqlx::query("SELECT 1").execute(pool).await.is_ok(),
            );
        }
        if let Some(client) = &self.mongodb {
            result.insert(
                "mongodb",
                client
                    .database("admin")
                    .run_command(mongodb::bson::doc! { "ping": 1 })
                    .await
                    .is_ok(),
            );
        }
        if let Some(manager) = &self.redis {
            let mut connection = manager.clone();
            result.insert(
                "redis",
                redis::cmd("PING")
                    .query_async::<String>(&mut connection)
                    .await
                    .is_ok(),
            );
        }
        result
    }
}
