use crate::config::AppConfig;
use actix_web::{HttpResponse, Responder, get, post, web};
use chrono::{DateTime, Utc};
use once_cell::sync::Lazy;
use serde::{Deserialize, Serialize};
use uuid::Uuid;

// use std::env;
// static BASE_URL: Lazy<String> = Lazy::new(|| {
//     env::var("YUNWU_BASE_URL").unwrap_or_else(|_| "https://yunwu.ai".to_string())
// });

// --- Request Body ---
#[derive(Deserialize, Serialize, Debug)]
#[serde(default)]
struct CreatePredictionRequest {
    pub prompt: String,
    pub image_prompt: Option<String>,
    pub aspect_ratio: String,
    pub output_format: String,
    pub output_quality: u8,
    pub safety_tolerance: u8,
    pub prompt_upsampling: bool,
}

impl Default for CreatePredictionRequest {
    fn default() -> Self {
        Self {
            prompt: "".to_string(),
            image_prompt: None,
            aspect_ratio: "1:1".to_string(),
            output_format: "png".to_string(),
            output_quality: 80,
            safety_tolerance: 3,
            prompt_upsampling: true,
        }
    }
}

// --- Response Body ---
#[derive(Serialize)]
pub struct CreatePredictionResponse {
    pub completed_at: DateTime<Utc>,
    pub created_at: DateTime<Utc>,
    pub data_removed: bool,
    pub error: Option<String>,
    pub id: String,
    pub input: CreatePredictionRequest,
    pub logs: String,
    pub metrics: Metrics,
    pub output: String,
    pub started_at: DateTime<Utc>,
    pub status: String,
    pub urls: Urls,
    pub version: String,
}

#[derive(Serialize)]
pub struct Metrics {
    pub image_count: u32,
    pub predict_time: f64,
    pub total_time: f64,
}

#[derive(Serialize, Deserialize)]
pub struct Urls {
    pub stream: String,
    pub get: String,
    pub cancel: String, // cancel task
}

#[derive(Deserialize, Debug)]
pub struct CreatePredictionPath {
    pub version: String,
    pub provider: String,
    pub model: String,
}

#[post("/{version}/models/{provider}/{model}/predictions")]
async fn create_prediction(
    path: web::Path<CreatePredictionPath>,
    payload: web::Json<CreatePredictionRequest>,
    cfg: web::Data<AppConfig>,
) -> impl Responder {
    let p = path.into_inner();
    tracing::info!(
        version = %p.version,
        provider = %p.provider,
        model = %p.model,
        "create prediction"
    );
    // or: tracing::info!(path = ?p, "create prediction");
    let now = Utc::now();
    let req = payload.into_inner();

    println!("Received request:");
    println!("  prompt: {}", req.prompt);
    match &req.image_prompt {
        Some(img) => println!("  image_prompt: {}", img),
        None => println!("  image_prompt: None"),
    }
    println!("  aspect_ratio: {}", req.aspect_ratio);
    println!("  output_format: {}", req.output_format);
    println!("  output_quality: {}", req.output_quality);
    println!("  safety_tolerance: {}", req.safety_tolerance);
    println!("  prompt_upsampling: {}", req.prompt_upsampling);

    let id = Uuid::new_v4().to_string();

    let response = CreatePredictionResponse {
        completed_at: now,
        created_at: now,
        data_removed: false,
        error: None,
        id: id.clone(),
        input: req,
        logs: "Running prediction... \nUsing seed: 47744\nGenerating image...\nGenerated image in 3.6sec\nDownloaded image in 0.15sec".into(),
        metrics: Metrics {
            image_count: 1,
            predict_time: 3.805898917,
            total_time: 3.8146,
        },
        output: "https://replicate.delivery/czjl/XetPfMnnBtnyLUNiNcnl2Hneyeo8AsfsOl2AG5Znql5f3VK9E/tmpuv7lgrx7.jpg".into(),
        started_at: now,
        status: "succeeded".into(),
        urls: Urls {
            stream: "https://stream.replicate.com/v1/files/fddq-rdnmuouasiaorsbl2b5xarywbmuu4222kby6hmoz55vdnnbwtqbq".into(),
            get: format!("https://api.replicate.com/v1/predictions/{}", id),
            cancel: format!("https://api.replicate.com/v1/predictions/{}/cancel", id),
        },
        version: "hidden".into(),
    };

    HttpResponse::Ok().json(response)
}

// --- GET /{version}/predictions/{id} ---

#[derive(Deserialize)]
pub struct GetPredictionPath {
    pub version: String,
    pub id: String,
}

#[get("/{version}/predictions/{id}")]
async fn get_prediction(path: web::Path<GetPredictionPath>) -> impl Responder {
    let req = CreatePredictionRequest {
        prompt: "black forest gateau cake spelling out the words \"FLUX 1 . 1 Pro\", tasty, food photography".into(),
        image_prompt: None,
        aspect_ratio: "1:1".into(),
        output_format: "webp".into(),
        output_quality: 80,
        safety_tolerance: 2,
        prompt_upsampling: true,
    };

    let now = Utc::now();
    let id = "aa".to_string();

    let response = CreatePredictionResponse {
        completed_at: now,
        created_at: now,
        data_removed: false,
        error: None,
        id: id.clone(),
        input: req,
        logs: "Running prediction... \nUsing seed: 47744\nGenerating image...\nGenerated image in 3.6sec\nDownloaded image in 0.15sec".into(),
        metrics: Metrics {
            image_count: 1,
            predict_time: 3.805898917,
            total_time: 3.8146,
        },
        output: "https://replicate.delivery/czjl/XetPfMnnBtnyLUNiNcnl2Hneyeo8AsfsOl2AG5Znql5f3VK9E/tmpuv7lgrx7.jpg".into(),
        started_at: now,
        status: "succeeded".into(),
        urls: Urls {
            stream: "https://stream.replicate.com/v1/files/fddq-rdnmuouasiaorsbl2b5xarywbmuu4222kby6hmoz55vdnnbwtqbq".into(),
            get: format!("https://api.replicate.com/v1/predictions/{}", id),
            cancel: format!("https://api.replicate.com/v1/predictions/{}/cancel", id),
        },
        version: "hidden".into(),
    };

    HttpResponse::Ok().json(response)
}
