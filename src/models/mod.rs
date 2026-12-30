use anyhow::{Context, Result};
use sqlx::{MySql, Pool};

pub mod vc_events;
pub mod votecounter;

pub type Database = Pool<MySql>;

pub async fn setup_database(database_url: &str) -> Result<Database> {
    let database = Database::connect(database_url)
        .await
        .context("Failed to connect to MySQL")?;

    sqlx::migrate!()
        .run(&database)
        .await
        .context("Failed to run database migrations")?;

    Ok(database)
}
