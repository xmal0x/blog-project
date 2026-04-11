use std::sync::Arc;
use tracing::instrument;

use crate::{
    data::user_repository::UserRepository,
    domain::{error::BlogError, user::User},
    infrastructure::{
        jwt::{Claims, JwtService},
        security::{hash_password, verify_password},
    },
};

#[derive(Clone)]
pub struct AuthService<R: UserRepository + 'static> {
    repo: Arc<R>,
    keys: JwtService,
}

impl<R> AuthService<R>
where
    R: UserRepository + 'static,
{
    pub fn new(repo: Arc<R>, keys: JwtService) -> Self {
        Self { repo, keys }
    }

    #[instrument(skip(self))]
    pub async fn register(
        &self,
        username: String,
        email: String,
        password: String,
    ) -> Result<User, BlogError> {
        let hash = hash_password(&password).map_err(|err| BlogError::Internal(err.to_string()))?;
        let user = User::new(username, email.to_lowercase(), hash);
        self.repo.create(user).await.map_err(BlogError::from)
    }

    #[instrument(skip(self))]
    pub async fn login(&self, username: &str, password: &str) -> Result<(i64, String), BlogError> {
        let user = self
            .repo
            .find_by_username(&username)
            .await
            .map_err(BlogError::from)?
            .ok_or_else(|| BlogError::Unauthorized)?;

        let valid =
            verify_password(password, &user.password_hash).map_err(|_| BlogError::Unauthorized)?;
        if !valid {
            return Err(BlogError::Unauthorized);
        };

        let token = self
            .keys
            .generate_token(user.id, &user.username)
            .map_err(|err| BlogError::Internal(err.to_string()));

        Ok((user.id, token.unwrap()))
    }

    pub fn verify_token(&self, token: &str) -> Result<Claims, BlogError> {
        self.keys
            .verify_token(token)
            .map_err(|_| BlogError::Unauthorized)
    }
}
