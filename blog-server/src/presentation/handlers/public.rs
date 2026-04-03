use actix_web::{HttpRequest, HttpResponse, Responder, Scope, get, post, web};
use chrono::Utc;
use tracing::info;

use crate::{
    application::auth_service::AuthService,
    data::user_repository::PostgresUserRepository,
    domain::{
        error::BlogError,
        user::{LoginRequest, RegisterRequest},
    },
    presentation::dto::{HealthResponse, LoginResponse, RegisterResponse},
};

pub fn scope() -> Scope {
    web::scope("/public")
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
async fn register(
    service: web::Data<AuthService<PostgresUserRepository>>,
    payload: web::Json<RegisterRequest>,
) -> Result<impl Responder, BlogError> {
    let user = service
        .register(
            payload.username.clone(),
            payload.email.clone(),
            payload.password.clone(),
        )
        .await?;

    info!(username = %user.username, email = %user.email, "user registered");
    Ok(HttpResponse::Created().json(RegisterResponse {
        username: user.username,
        email: user.email,
    }))
}

#[post("/login")]
async fn login(
    service: web::Data<AuthService<PostgresUserRepository>>,
    payload: web::Json<LoginRequest>,
) -> Result<impl Responder, BlogError> {
    let jwt = service.login(&payload.username, &payload.password).await?;
    info!(username = %payload.username, "user logged in");
    Ok(HttpResponse::Ok().json(LoginResponse {
        token: jwt,
        username: String::from(&payload.username),
    }))
}

#[get("/posts")]
async fn get_posts(req: HttpRequest) -> Result<HttpResponse, BlogError> {
    info!("post updated");

    Ok(HttpResponse::Created().json({}))
}
