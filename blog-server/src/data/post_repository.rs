use async_trait::async_trait;
use sqlx::{PgPool, Row, postgres::PgRow};
use tracing::{error, info};

use crate::domain::{error::DomainError, post::Post};

#[async_trait]
pub trait PostRepository: Send + Sync {
    async fn create(&self, post: Post) -> Result<Post, DomainError>;
    async fn get(&self, id: i64) -> Result<Option<Post>, DomainError>;
    async fn list(&self, limit: i32, offset: i32) -> Result<Vec<Post>, DomainError>;
    async fn update(&self, post: Post) -> Result<Post, DomainError>;
    async fn delete(&self, id: i64) -> Result<bool, DomainError>;
}

fn map_row(row: PgRow) -> Result<Post, DomainError> {
    let decode_err = |e: sqlx::Error| DomainError::Internal(format!("row decode error: {}", e));

    Ok(Post {
        id: row.try_get("id").map_err(decode_err)?,
        title: row.try_get("title").map_err(decode_err)?,
        content: row.try_get("content").map_err(decode_err)?,
        author_id: row.try_get("author_id").map_err(decode_err)?,
        created_at: row.try_get("created_at").map_err(decode_err)?,
        updated_at: row.try_get("updated_at").map_err(decode_err)?,
    })
}

#[derive(Clone)]
pub struct PostgresPostRepository {
    pool: PgPool,
}

impl PostgresPostRepository {
    pub fn new(pool: PgPool) -> Self {
        Self { pool }
    }
}

#[async_trait]
impl PostRepository for PostgresPostRepository {
    async fn get(&self, id: i64) -> Result<Option<Post>, DomainError> {
        let maybe_row = sqlx::query(
            r#"
            SELECT id, title, content, author_id, created_at, updated_at
            FROM posts
            WHERE id = $1
            "#,
        )
        .bind(id)
        .fetch_optional(&self.pool)
        .await
        .map_err(|e| {
            error!("failed to fetch post {}: {}", id, e);
            DomainError::Internal(format!("database error: {}", e))
        })?;

        match maybe_row {
            Some(row) => Ok(Some(map_row(row)?)),
            None => Ok(None),
        }
    }

    async fn list(&self, limit: i32, offset: i32) -> Result<Vec<Post>, DomainError> {
        let rows = sqlx::query(
            r#"
            SELECT id, title, content, author_id, created_at, updated_at
            FROM posts
            ORDER BY id
            LIMIT $1 OFFSET $2
            "#,
        )
        .bind(limit)
        .bind(offset)
        .fetch_all(&self.pool)
        .await
        .map_err(|e| {
            error!("failed to list posts: {}", e);
            DomainError::Internal(format!("database error: {}", e))
        })?;

        rows.into_iter().map(map_row).collect::<Result<Vec<_>, _>>()
    }

    async fn create(&self, post: Post) -> Result<Post, DomainError> {
        let row = sqlx::query(
            r#"
            INSERT INTO posts (title, content, author_id)
            VALUES ($1, $2, $3)
            RETURNING id, title, content, author_id, created_at, updated_at
            "#,
        )
        .bind(post.title)
        .bind(post.content)
        .bind(post.author_id)
        .fetch_one(&self.pool)
        .await
        .map_err(|e| {
            error!("failed to create post: {}", e);
            DomainError::Internal(format!("database error: {}", e))
        })?;

        let post = map_row(row)?;
        info!(author_id = %post.author_id, title = %post.title, "post created");
        Ok(post)
    }

    async fn update(&self, post: Post) -> Result<Post, DomainError> {
        let row = sqlx::query(
            r#"
            UPDATE posts
            SET title = $1, content = $2, updated_at = NOW()
            WHERE id = $3
            RETURNING id, title, content, author_id, created_at, updated_at
            "#,
        )
        .bind(post.title)
        .bind(post.content)
        .bind(post.id)
        .fetch_optional(&self.pool)
        .await
        .map_err(|e| {
            error!("failed to update post {}: {}", post.id, e);
            DomainError::Internal(format!("database error: {}", e))
        })?;

        match row {
            Some(row) => {
                let post = map_row(row)?;
                info!(
                    post_id = post.id,
                    author_id = post.author_id,
                    title = post.title,
                    "post updated"
                );
                Ok(post)
            }
            None => Err(DomainError::PostNotFound(post.id)),
        }
    }

    async fn delete(&self, id: i64) -> Result<bool, DomainError> {
        let result = sqlx::query(
            r#"
            DELETE FROM posts WHERE id = $1
            "#,
        )
        .bind(id)
        .execute(&self.pool)
        .await
        .map_err(|e| {
            error!("failed to delete post: {}", e);
            DomainError::Internal(format!("database error: {}", e))
        })?;

        Ok(result.rows_affected() > 0)
    }
}
