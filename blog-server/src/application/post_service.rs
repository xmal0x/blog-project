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
}
