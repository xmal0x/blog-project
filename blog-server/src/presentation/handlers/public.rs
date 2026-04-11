use std::sync::Arc;

use actix_web::{HttpResponse, Responder, Scope, get, post, web};
use chrono::Utc;
use tracing::info;

use crate::{
    application::{auth_service::AuthService, post_service::PostService},
    data::{post_repository::PostgresPostRepository, user_repository::PostgresUserRepository},
    domain::{
        error::BlogError,
        user::{LoginRequest, RegisterRequest},
    },
    presentation::dto::{
        HealthResponse, ListPostsQuery, LoginResponse, PostResponse, RegisterResponse,
    },
};

pub fn scope() -> Scope {
    web::scope("/public")
        .service(health)
        .service(register)
        .service(login)
        .service(get_post)
        .service(list_posts)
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
    service: web::Data<Arc<AuthService<PostgresUserRepository>>>,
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
    service: web::Data<Arc<AuthService<PostgresUserRepository>>>,
    payload: web::Json<LoginRequest>,
) -> Result<impl Responder, BlogError> {
    let (user_id, jwt) = service.login(&payload.username, &payload.password).await?;
    info!(username = %payload.username, "user logged in");
    Ok(HttpResponse::Ok().json(LoginResponse {
        token: jwt,
        username: String::from(&payload.username),
        user_id,
    }))
}

#[get("/posts")]
async fn list_posts(
    query: web::Query<ListPostsQuery>,
    service: web::Data<Arc<PostService<PostgresPostRepository>>>,
) -> Result<HttpResponse, BlogError> {
    let offset = query.offset.unwrap_or(0);
    let limit = query.limit.unwrap_or(10);

    let posts = service.list_posts(limit, offset).await?;
    let response: Vec<_> = posts.into_iter().map(PostResponse::from).collect();

    info!(
        // request_id = %request_id(&req),
        count = response.len(),
        "posts listed"
    );

    Ok(HttpResponse::Ok().json(response))
}

#[get("/posts/{id}")]
async fn get_post(
    path: web::Path<i64>,
    service: web::Data<Arc<PostService<PostgresPostRepository>>>,
) -> Result<HttpResponse, BlogError> {
    let post_id = path.into_inner();
    let post = service.get_post(post_id).await?;

    info!(
        // request_id = %request_id(&req),
        post_id = post_id,
        post_title = post.title,
        "get post"
    );

    Ok(HttpResponse::Ok().json(PostResponse::from(post)))
}
