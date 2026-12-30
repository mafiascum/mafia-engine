use anyhow::{Context, Result};
use std::env;

pub struct Config {
    pub database_url: String,
}

impl Config {
    pub fn load() -> Result<Self> {
        let database_url = env::var("DATABASE_URL").context("DATABASE_URL is required")?;
        Ok(Self { database_url })
    }
}
