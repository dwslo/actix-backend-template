use actix_web::{App, HttpServer, web};
mod config;
mod db;
mod error;
mod models;
mod routes;
use std::any::type_name;
use tracing_appender::rolling;
use tracing_subscriber::fmt::time::UtcTime;
use tracing_subscriber::{EnvFilter, fmt, layer::SubscriberExt, util::SubscriberInitExt};

fn type_of<T>(_: &T) -> &'static str {
    type_name::<T>()
}

#[actix_web::main]
async fn main() -> std::io::Result<()> {
    // Load .env file ONCE
    dotenvy::dotenv().ok();

    let cfg = config::AppConfig::from_env();
    let host = cfg.server_host.clone();
    let port = cfg.port;
    let log_dir = cfg.logs.clone();

    std::fs::create_dir_all(&log_dir).ok();
    let appender = rolling::hourly(&log_dir, "aihub.log.json");
    let (file_writer, _guard) = tracing_appender::non_blocking(appender);
    let filter = EnvFilter::try_from_default_env()
        .unwrap_or_else(|_| EnvFilter::new("info,actix_web=info,sqlx=warn,aihub=debug"));
    let stdout_layer =
        fmt::layer().with_target(false).with_line_number(true).with_file(true).compact();

    // File (JSON + hourly rotation)
    let file_layer = fmt::layer()
        .json() // JSON output
        .with_ansi(false) // no color codes in file
        .with_line_number(true)
        .with_file(true)
        .with_target(false)
        .with_timer(UtcTime::rfc_3339()) // timestamp field in RFC3339
        .with_writer(file_writer);

    tracing_subscriber::registry()
        .with(filter)
        .with(stdout_layer) // remove this line if you want file-only
        .with(file_layer)
        .init();

    tracing::info!("🚀 Log system initialized");

    let pool = db::init_pool(&cfg.database_url).await.expect("DB pool");
    sqlx::migrate!("./migrations").run(&pool).await.expect("migrations");

    tracing::info!("🚀 Server on http://{}:{}", cfg.server_host, cfg.port);

    HttpServer::new(move || {
        App::new()
            .app_data(web::Data::new(pool.clone()))
            .app_data(web::Data::new(cfg.clone()))
            .configure(routes::init)
    })
    .bind((host.as_str(), port))?
    .run()
    .await
}
