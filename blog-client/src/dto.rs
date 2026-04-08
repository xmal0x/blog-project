use crate::blog;
use chrono::{DateTime, Utc};
use serde::{Deserialize, Serialize};

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub struct RegisterRequestDto {
    pub email: String,
    pub username: String,
    pub password: String,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub struct RegisterResponseDto {
    pub username: String,
    pub email: String,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub struct LoginRequestDto {
    pub username: String,
    pub password: String,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub struct LoginResponseDto {
    pub username: String,
    pub token: String,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub struct CreatePostRequestDto {
    pub title: String,
    pub content: String,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub struct CreatePostResponseDto {
    pub post: Option<Post>,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub struct GetPostRequestDto {
    pub id: i64,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub struct GetPostResponseDto {
    pub post: Option<Post>,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub struct UpdatePostRequestDto {
    pub title: String,
    pub content: String,
    pub id: i64,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub struct UpdatePostResponseDto {
    pub post: Option<Post>,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub struct DeletePostRequestDto {
    pub id: i64,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub struct DeletePostResponseDto {}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub struct ListPostsRequestDto {
    pub offset: i32,
    pub limit: i32,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub struct ListPostsResponseDto {
    pub posts: Vec<Post>,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub struct Post {
    pub id: i64,
    pub title: String,
    pub content: String,
    pub author_id: i64,
    pub created_at: DateTime<Utc>,
    pub updated_at: DateTime<Utc>,
}

impl From<blog::Post> for Post {
    fn from(p: blog::Post) -> Self {
        Self {
            id: p.id,
            title: p.title,
            content: p.content,
            author_id: p.author_id,
            created_at: DateTime::<Utc>::from_timestamp(p.created_at, 0).unwrap_or_default(),
            updated_at: DateTime::<Utc>::from_timestamp(p.updated_at, 0).unwrap_or_default(),
        }
    }
}
