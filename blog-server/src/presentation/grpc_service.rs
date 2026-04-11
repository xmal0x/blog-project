use std::sync::Arc;

use tonic::{Request, Response, Status};

use crate::{
    application::{auth_service::AuthService, post_service::PostService},
    blog::{
        CreatePostRequest, CreatePostResponse, DeletePostRequest, DeletePostResponse,
        GetPostRequest, GetPostResponse, ListPostsRequest, ListPostsResponse, LoginRequest,
        LoginResponse, Post, RegisterRequest, RegisterResponse, UpdatePostRequest,
        UpdatePostResponse, blog_service_server::BlogService,
    },
    data::{post_repository::PostgresPostRepository, user_repository::PostgresUserRepository},
};

#[derive(Clone)]
pub struct BlogGrpcService {
    auth_service: Arc<AuthService<PostgresUserRepository>>,
    post_service: Arc<PostService<PostgresPostRepository>>,
}

impl BlogGrpcService {
    pub fn new(
        auth_service: Arc<AuthService<PostgresUserRepository>>,
        post_service: Arc<PostService<PostgresPostRepository>>,
    ) -> Self {
        Self {
            auth_service,
            post_service,
        }
    }
}

fn ensure_owner(post_id: i64, user_id: i64) -> Result<(), Status> {
    if post_id != user_id {
        Err(Status::unauthenticated("Missing or invalid token"))
    } else {
        Ok(())
    }
}

#[tonic::async_trait]
impl BlogService for BlogGrpcService {
    async fn register(
        &self,
        request: Request<RegisterRequest>,
    ) -> Result<Response<RegisterResponse>, Status> {
        let req = request.into_inner();

        let result = self
            .auth_service
            .register(req.username, req.email, req.password)
            .await;

        match result {
            Ok(user) => {
                tracing::info!(
                    "Register user: id={}, username={}, email={}",
                    user.id,
                    user.username,
                    user.email
                );

                Ok(Response::new(RegisterResponse {
                    username: user.username,
                    email: user.email,
                }))
            }
            Err(e) => Err(Status::internal(format!("Register error {}", e))),
        }
    }

    async fn login(
        &self,
        request: Request<LoginRequest>,
    ) -> Result<Response<LoginResponse>, Status> {
        let req = request.into_inner();

        let result = self.auth_service.login(&req.username, &req.password).await;

        match result {
            Ok((_, token)) => {
                tracing::info!("Register user: token={}, username={}", token, &req.username,);

                Ok(Response::new(LoginResponse {
                    username: req.username,
                    token: token,
                }))
            }
            Err(e) => Err(Status::internal(format!("Login error {}", e))),
        }
    }

    async fn create_post(
        &self,
        request: Request<CreatePostRequest>,
    ) -> Result<Response<CreatePostResponse>, Status> {
        let token = request
            .metadata()
            .get("authorization")
            .and_then(|v| v.to_str().ok())
            .and_then(|s| s.strip_prefix("Bearer "))
            .ok_or_else(|| Status::unauthenticated("Missing or invalid token"))?;

        let claims = self
            .auth_service
            .verify_token(token)
            .map_err(|_| Status::unauthenticated("Invalid token"))?;

        let req = request.into_inner();

        let post = self
            .post_service
            .create_post(&req.title, &req.content, claims.user_id)
            .await
            .map_err(|e| Status::internal(format!("Create post error: {}", e)))?;

        tracing::info!("Created post: id={}, title={}", post.id, post.title);

        Ok(Response::new(CreatePostResponse {
            post: Some(Post {
                title: post.title,
                content: post.content,
                created_at: post.created_at.timestamp(),
                updated_at: post.updated_at.timestamp(),
                author_id: post.author_id,
                id: post.id,
            }),
        }))
    }

    async fn update_post(
        &self,
        request: Request<UpdatePostRequest>,
    ) -> Result<Response<UpdatePostResponse>, Status> {
        let token = request
            .metadata()
            .get("authorization")
            .and_then(|v| v.to_str().ok())
            .and_then(|s| s.strip_prefix("Bearer "))
            .ok_or_else(|| Status::unauthenticated("Missing or invalid token"))?;

        let claims = self
            .auth_service
            .verify_token(token)
            .map_err(|_| Status::unauthenticated("Invalid token"))?;

        let req = request.into_inner();

        let post = self
            .post_service
            .get_post(req.id)
            .await
            .map_err(|_| Status::not_found("Post not found"))?;

        ensure_owner(post.author_id, claims.user_id)?;

        let post = self
            .post_service
            .update_post(req.id, &req.title, &req.content)
            .await
            .map_err(|e| Status::internal(format!("Update post error: {}", e)))?;

        tracing::info!("Updated post: id={}, title={}", post.id, post.title);

        Ok(Response::new(UpdatePostResponse {
            post: Some(Post {
                title: post.title,
                content: post.content,
                created_at: post.created_at.timestamp(),
                updated_at: post.updated_at.timestamp(),
                author_id: post.author_id,
                id: post.id,
            }),
        }))
    }

    async fn delete_post(
        &self,
        request: Request<DeletePostRequest>,
    ) -> Result<Response<DeletePostResponse>, Status> {
        let token = request
            .metadata()
            .get("authorization")
            .and_then(|v| v.to_str().ok())
            .and_then(|s| s.strip_prefix("Bearer "))
            .ok_or_else(|| Status::unauthenticated("Missing or invalid token"))?;

        let claims = self
            .auth_service
            .verify_token(token)
            .map_err(|_| Status::unauthenticated("Invalid token"))?;

        let req = request.into_inner();

        let post = self
            .post_service
            .get_post(req.id)
            .await
            .map_err(|_| Status::not_found("Post not found"))?;

        ensure_owner(post.author_id, claims.user_id)?;

        let is_deleted = self
            .post_service
            .delete_post(req.id)
            .await
            .map_err(|e| Status::internal(format!("Delete post error: {}", e)))?;

        if is_deleted {
            tracing::info!("Delete post: id={}", req.id);
            Ok(Response::new(DeletePostResponse {}))
        } else {
            tracing::info!("Delete post not found: id={}", req.id);

            Err(Status::not_found("Post not found"))
        }
    }

    async fn get_post(
        &self,
        request: Request<GetPostRequest>,
    ) -> Result<Response<GetPostResponse>, Status> {
        let req = request.into_inner();

        let post = self
            .post_service
            .get_post(req.id)
            .await
            .map_err(|e| Status::internal(format!("Get post error: {}", e)))?;

        tracing::info!("Get post: id={}, title={}", post.id, post.title);

        Ok(Response::new(GetPostResponse {
            post: Some(Post {
                title: post.title,
                content: post.content,
                created_at: post.created_at.timestamp(),
                updated_at: post.updated_at.timestamp(),
                author_id: post.author_id,
                id: post.id,
            }),
        }))
    }

    async fn list_posts(
        &self,
        request: Request<ListPostsRequest>,
    ) -> Result<Response<ListPostsResponse>, Status> {
        let req = request.into_inner();

        let posts = self
            .post_service
            .list_posts(req.limit, req.offset)
            .await
            .map_err(|e| Status::internal(format!("List posts error: {}", e)))?;

        tracing::info!("List posts: len={}", posts.len());

        Ok(Response::new(ListPostsResponse {
            posts: posts
                .iter()
                .map(|post| Post {
                    title: post.title.clone(),
                    content: post.content.clone(),
                    created_at: post.created_at.timestamp(),
                    updated_at: post.updated_at.timestamp(),
                    author_id: post.author_id,
                    id: post.id,
                })
                .collect(),
        }))
    }
}
