use dotenvy::from_path;
use once_cell::sync::Lazy;
use std::env;
use std::path::Path;

pub static YUNWU_BASE_URL: Lazy<String> =
    Lazy::new(|| env::var("YUNWU_BASE_URL").unwrap_or_else(|_| "https://yunwu.ai".to_string()));

pub static PORT: Lazy<u16> = Lazy::new(|| {
    env::var("PORT")
        .unwrap_or_else(|_| "8080".to_string())
        .parse::<u16>()
        .expect("PORT must be a valid u16")
});

pub static SERVER_HOST: Lazy<String> = Lazy::new(|| {
    env::var("SERVER_HOST")
    .unwrap_or_else(|_| "127.0.0.1".to_string())
});

pub fn init() {
    let env_path = Path::new(".env.dev");
    from_path(env_path).expect("Failed to laod .env.dev")
}
