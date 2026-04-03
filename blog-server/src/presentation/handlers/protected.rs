use actix_web::{HttpRequest, HttpResponse, Scope, delete, get, post, put, web};
use tracing::info;

use crate::{
    application::post_service::PostService,
    data::post_repository::PostgresPostRepository,
    domain::{error::BlogError, post::CreatePostRequest},
    presentation::{auth::AuthenticatedUser, dto::PostResponse},
};

pub fn scope() -> Scope {
    web::scope("/protected").service(create_post)
}

#[post("/posts")]
async fn create_post(
    _: HttpRequest,
    user: AuthenticatedUser,
    service: web::Data<PostService<PostgresPostRepository>>,
    payload: web::Json<CreatePostRequest>,
) -> Result<HttpResponse, BlogError> {
    info!("post created");
    let post = service
        .create_post(&payload.title, &payload.content, user.user_id)
        .await?;
    let response = PostResponse::from(post);

    info!(
        // request_id = %request_id(&req),
        user_id = %user.user_id,
        account_id = response.id,
        "account created"
    );

    Ok(HttpResponse::Created().json({}))
}

#[put("/posts/{id}")]
async fn update_post(req: HttpRequest) -> Result<HttpResponse, BlogError> {
    info!("post updated");

    Ok(HttpResponse::Created().json({}))
}

#[delete("/posts/{id}")]
async fn delete_post(req: HttpRequest) -> Result<HttpResponse, BlogError> {
    info!("post updated");

    Ok(HttpResponse::Created().json({}))
}

// fn request_id(req: &HttpRequest) -> String {
//     req.extensions()
//         .get::<crate::presentation::middleware::RequestId>()
//         .map(|rid| rid.0.clone())
//         .unwrap_or_else(|| "unknown".into())
// }
