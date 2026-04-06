use std::sync::Arc;

use actix_web::{HttpResponse, Scope, delete, post, put, web};
use tracing::{error, info};

use crate::{
    application::post_service::PostService,
    data::post_repository::PostgresPostRepository,
    domain::{
        error::BlogError,
        post::{CreatePostRequest, UpdatePostRequest},
    },
    presentation::{auth::AuthenticatedUser, dto::PostResponse},
};

pub fn scope() -> Scope {
    web::scope("/protected")
        .service(create_post)
        .service(update_post)
        .service(delete_post)
}

fn ensure_owner(post: &PostResponse, user: &AuthenticatedUser) -> Result<(), BlogError> {
    if post.author_id != user.user_id {
        Err(BlogError::Unauthorized)
    } else {
        Ok(())
    }
}

#[post("/posts")]
async fn create_post(
    user: AuthenticatedUser,
    service: web::Data<Arc<PostService<PostgresPostRepository>>>,
    payload: web::Json<CreatePostRequest>,
) -> Result<HttpResponse, BlogError> {
    let post = service
        .create_post(&payload.title, &payload.content, user.user_id)
        .await?;
    let response = PostResponse::from(post);

    info!(
        // request_id = %request_id(&req),
        user_id = %user.user_id,
        post_id = response.id,
        "post created"
    );

    Ok(HttpResponse::Created().json(response))
}

#[put("/posts/{id}")]
async fn update_post(
    user: AuthenticatedUser,
    service: web::Data<Arc<PostService<PostgresPostRepository>>>,
    path: web::Path<i64>,
    payload: web::Json<UpdatePostRequest>,
) -> Result<HttpResponse, BlogError> {
    let post_id = path.into_inner();
    let post = service.get_post(post_id).await?;
    let response = PostResponse::from(post.clone());
    ensure_owner(&response, &user)?;

    let post = service
        .update_post(post_id, &payload.title, &payload.content)
        .await?;

    let response = PostResponse::from(post);

    info!(
        // request_id = %request_id(&req),
        user_id = %user.user_id,
        post_id = response.id,
        "post updated"
    );

    Ok(HttpResponse::Ok().json(response))
}

#[delete("/posts/{id}")]
async fn delete_post(
    user: AuthenticatedUser,
    service: web::Data<Arc<PostService<PostgresPostRepository>>>,
    path: web::Path<i64>,
) -> Result<HttpResponse, BlogError> {
    let post_id = path.into_inner();
    let post = service.get_post(post_id).await?;
    let response = PostResponse::from(post.clone());
    ensure_owner(&response, &user)?;

    let deleted = service.delete_post(post_id).await?;

    if !deleted {
        error!(
            // request_id = %request_id(&req),
            user_id = %user.user_id,
            post_id = response.id,
            "post not found"
        );

        return Ok(HttpResponse::NotFound().json(serde_json::json!({ "post_id": response.id})));
    }

    info!(
        // request_id = %request_id(&req),
        user_id = %user.user_id,
        post_id = response.id,
        "post deleted"
    );

    Ok(HttpResponse::NoContent().json(serde_json::json!({ "post_id": response.id})))
}

// fn request_id(req: &HttpRequest) -> String {
//     req.extensions()
//         .get::<crate::presentation::middleware::RequestId>()
//         .map(|rid| rid.0.clone())
//         .unwrap_or_else(|| "unknown".into())
// }
