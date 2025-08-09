use actix_web::web;
pub mod generate_images;
pub mod health;
pub mod users;

pub fn init(cfg: &mut web::ServiceConfig) {
    cfg.service(health::health)
        .service(users::list_users)
        .service(generate_images::get_prediction)
        .service(generate_images::create_prediction);
}
