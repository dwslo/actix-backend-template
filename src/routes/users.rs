use actix_web::{get, Responder, HttpResponse, web};
use serde::Serialize;
use sqlx::PgPool;

#[derive(Serialize)]
struct UserRecord {
    id: uuid::Uuid,
    email: String,
    name: String,
    created_at: chrono::DateTime<chrono::Utc>,
}

#[get("/users")]
pub async fn list_users(pool: web::Data<PgPool>) -> impl Responder {
    let rows = sqlx::query_as!(
        UserRecord,
        r#"SELECT id, email, name, created_at FROM users ORDER BY created_at DESC"#
    )
    .fetch_all(&**pool)
    .await;

    match rows {
        Ok(r) => HttpResponse::Ok().json(r),
        Err(e) => {
            eprintln!("DB error: {e}");
            HttpResponse::InternalServerError().finish()
        }
    }
}
