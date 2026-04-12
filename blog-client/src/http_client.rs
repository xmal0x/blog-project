use reqwest::Client;

use crate::{
    dto::{
        CreatePostRequestDto, CreatePostResponseDto, DeletePostRequestDto, DeletePostResponseDto,
        GetPostResponseDto, ListPostsRequestDto, ListPostsResponseDto, LoginRequestDto,
        LoginResponseDto, Post, RegisterRequestDto, RegisterResponseDto, UpdatePostRequestDto,
        UpdatePostResponseDto,
    },
    error::BlogClientError,
};

#[derive(Clone)]
pub struct HttpClient {
    client: Client,
    base_url: String,
}

impl HttpClient {
    pub fn new(base_url: String) -> Self {
        let client = Client::builder()
            .build()
            .expect("failed to build http client");
        Self { client, base_url }
    }
}

impl HttpClient {
    pub async fn register(
        &mut self,
        email: String,
        username: String,
        password: String,
    ) -> Result<RegisterResponseDto, BlogClientError> {
        let url = format!("{}/public/register", self.base_url.trim_end_matches('/'));

        let resp = self
            .client
            .post(url)
            .json(&serde_json::json!(RegisterRequestDto {
                username,
                email,
                password
            }))
            .send()
            .await?
            .error_for_status()?;

        let data = resp.json::<RegisterResponseDto>().await?;

        Ok(data)
    }

    pub async fn login(
        &mut self,
        username: String,
        password: String,
    ) -> Result<LoginResponseDto, BlogClientError> {
        let url = format!("{}/public/login", self.base_url.trim_end_matches('/'));

        let response = self
            .client
            .post(url)
            .json(&serde_json::json!(LoginRequestDto { username, password }))
            .send()
            .await?
            .error_for_status()?;

        let data = response.json::<LoginResponseDto>().await?;

        Ok(data)
    }

    pub async fn create_post(
        &mut self,
        title: String,
        content: String,
        token: Option<String>,
    ) -> Result<CreatePostResponseDto, BlogClientError> {
        let url = format!("{}/protected/posts", self.base_url.trim_end_matches('/'));

        let mut request = self.client.post(url);

        if let Some(token) = token {
            request = request.bearer_auth(token);
        }

        let response = request
            .json(&serde_json::json!(CreatePostRequestDto { title, content }))
            .send()
            .await?
            .error_for_status()?;

        let data = response.json::<CreatePostResponseDto>().await?;

        Ok(data)
    }

    pub async fn get_post(&mut self, id: i64) -> Result<GetPostResponseDto, BlogClientError> {
        let url = format!(
            "{}/public/posts/{}",
            self.base_url.trim_end_matches('/'),
            id
        );

        let response = self
            .client
            .get(url)
            // .json(&serde_json::json!(GetPostRequestDto { id }))
            .send()
            .await?
            .error_for_status()?;

        let data = response.json::<Option<Post>>().await?;

        Ok(GetPostResponseDto { post: data })
    }

    pub async fn update_post(
        &mut self,
        id: i64,
        title: String,
        content: String,
        token: Option<String>,
    ) -> Result<UpdatePostResponseDto, BlogClientError> {
        let url = format!(
            "{}/protected/posts/{}",
            self.base_url.trim_end_matches('/'),
            id
        );

        let mut request = self.client.put(url);

        if let Some(token) = token {
            request = request.bearer_auth(token);
        }

        let response = request
            .json(&serde_json::json!(UpdatePostRequestDto {
                title,
                content,
                id
            }))
            .send()
            .await?
            .error_for_status()?;

        let data = response.json::<UpdatePostResponseDto>().await?;

        Ok(data)
    }

    pub async fn delete_post(
        &mut self,
        id: i64,
        token: Option<String>,
    ) -> Result<DeletePostResponseDto, BlogClientError> {
        let url = format!(
            "{}/protected/posts/{}",
            self.base_url.trim_end_matches('/'),
            id
        );

        let mut request = self.client.delete(url);

        if let Some(token) = token {
            request = request.bearer_auth(token);
        }

        let _ = request
            .json(&serde_json::json!(DeletePostRequestDto { id }))
            .send()
            .await?
            .error_for_status()?;

        Ok(DeletePostResponseDto {})
    }

    pub async fn list_posts(
        &mut self,
        offset: Option<i32>,
        limit: Option<i32>,
    ) -> Result<ListPostsResponseDto, BlogClientError> {
        let url = format!("{}/public/posts", self.base_url.trim_end_matches('/'),);

        let response = self
            .client
            .get(url)
            .json(&serde_json::json!(ListPostsRequestDto {
                limit: limit.unwrap_or(10),
                offset: offset.unwrap_or(0)
            }))
            .send()
            .await?
            .error_for_status()?;

        let posts = response.json::<Vec<Post>>().await?;

        Ok(ListPostsResponseDto { posts })
    }
}
