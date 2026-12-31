use anyhow::Result;
use sqlx::{PgPool, migrate::Migrator};

static MIGRATOR: Migrator = sqlx::migrate!("./database/postgres/migrations");

pub fn migrator() -> &'static Migrator {
    &MIGRATOR
}

pub async fn migrate(pool: &PgPool) -> Result<()> {
    MIGRATOR.run(pool).await?;
    Ok(())
}
