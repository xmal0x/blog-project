use actix_web::{HttpResponse, Responder, Scope, get, post, web};
use chrono::Utc;

use crate::presentation::dto::HealthResponse;

pub fn scope() -> Scope {
    web::scope("")
        .service(health)
        .service(register)
        .service(login)
}

#[get("/health")]
async fn health() -> impl Responder {
    HttpResponse::Ok().json(HealthResponse {
        status: "Ok",
        timestamp: Utc::now(),
    })
}

#[post("/register")]
async fn register() -> impl Responder {
    HttpResponse::Ok().json(HealthResponse {
        status: "Ok",
        timestamp: Utc::now(),
    })
}

#[post("/login")]
async fn login() -> impl Responder {
    HttpResponse::Ok().json(HealthResponse {
        status: "Ok",
        timestamp: Utc::now(),
    })
}
