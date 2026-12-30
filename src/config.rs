use std::{env, sync::LazyLock};

pub static CONFIG: LazyLock<Config> = LazyLock::new(Config::load);

pub struct Config {
    pub port: String,
}

impl Config {
    pub fn load() -> Self {
        let port = env::var("PORT").unwrap_or_else(|_| "3000".into());
        Self { port }
    }
}
