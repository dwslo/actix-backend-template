use dotenvy::dotenv;
use std::env;

#[derive(Clone)]
pub struct AppConfig {
    // app
    pub server_host: String,
    pub port: u16,
    pub rust_log: String,
    pub logs: String,
    pub database_url: String,
    // yunwu 
    pub yunwu_token: String,
    pub yunwu_base_url: String,
}

impl AppConfig {
    pub fn from_env() -> Self {
        dotenv().ok();
        Self {
            server_host: env::var("SERVER_HOST").unwrap_or_else(|_| "0.0.0.0".to_string()),
            port: env::var("PORT").ok().and_then(|s| s.parse().ok()).unwrap_or(8080),
            rust_log: env::var("RUST_LOG").ok().and_then(|s| s.parse().ok()).unwrap_or("info".to_string()), 
            database_url: env::var("DATABASE_URL").expect("DATABASE_URL is required"),
            yunwu_token: env::var("YUNWU_TOKEN").expect("YUNWU_TOKEN is required"),
            yunwu_base_url: env::var("YUNWU_BASE_URL").expect("YUNWU_BASE_URL is required"),
            logs: env::var("LOG_DIR").unwrap_or_else(|_| "logs".into())
        }
    }
}

