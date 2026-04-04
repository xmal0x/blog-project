use std::sync::Arc;

use tracing::instrument;

use crate::{
    data::post_repository::PostRepository,
    domain::{error::BlogError, post::Post},
};

#[derive(Clone)]
pub struct PostService<R: PostRepository + 'static> {
    repo: Arc<R>,
}

impl<R> PostService<R>
where
    R: PostRepository + 'static,
{
    pub fn new(repo: Arc<R>) -> Self {
        Self { repo }
    }

    #[instrument(skip(self))]
    pub async fn get_post(&self, id: i64) -> Result<Post, BlogError> {
        match self.repo.get(id).await.map_err(BlogError::from)? {
            Some(post) => Ok(post),
            None => Err(BlogError::NotFound(format!("post {}", id))),
        }
    }

    #[instrument(skip(self))]
    pub async fn list_posts(&self, limit: i32, offset: i32) -> Result<Vec<Post>, BlogError> {
        self.repo.list(limit, offset).await.map_err(BlogError::from)
    }

    #[instrument(skip(self))]
    pub async fn create_post(
        &self,
        title: &str,
        content: &str,
        author_id: i64,
    ) -> Result<Post, BlogError> {
        let post = Post::new(String::from(title), String::from(content), author_id)
            .map_err(BlogError::from)?;
        self.repo.create(post).await.map_err(BlogError::from)
    }

    #[instrument(skip(self))]
    pub async fn update_post(
        &self,
        id: i64,
        title: &str,
        content: &str,
    ) -> Result<Post, BlogError> {
        let mut post = self.get_post(id).await?;
        post.update(title.into(), content.into());
        self.repo.update(post).await.map_err(BlogError::from)
    }

    #[instrument(skip(self))]
    pub async fn delete_post(&self, id: i64) -> Result<bool, BlogError> {
        self.repo.delete(id).await.map_err(BlogError::from)
    }
}
