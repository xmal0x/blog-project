use crate::BlogClientError;
use crate::blog::blog_service_client::BlogServiceClient;
use crate::blog::{
    CreatePostRequest, DeletePostRequest, GetPostRequest, ListPostsRequest, LoginRequest,
    RegisterRequest, UpdatePostRequest,
};
use crate::dto::{
    CreatePostResponseDto, DeletePostResponseDto, GetPostResponseDto, ListPostsResponseDto,
    LoginResponseDto, RegisterResponseDto, UpdatePostResponseDto,
};
use tonic::Request;

pub struct GrpcClient {
    client: BlogServiceClient<tonic::transport::Channel>,
}

impl GrpcClient {
    pub async fn connect(addr: String) -> Result<Self, BlogClientError> {
        let client = BlogServiceClient::connect(addr).await?;
        Ok(Self { client })
    }
}

impl GrpcClient {
    pub async fn register(
        &mut self,
        email: String,
        username: String,
        password: String,
    ) -> Result<RegisterResponseDto, BlogClientError> {
        let request = Request::new(RegisterRequest {
            email,
            username,
            password,
        });

        let response = self.client.register(request).await?;
        let result = response.into_inner();

        Ok(RegisterResponseDto {
            username: result.username,
            email: result.email,
        })
    }

    pub async fn login(
        &mut self,
        username: String,
        password: String,
    ) -> Result<LoginResponseDto, BlogClientError> {
        let request = Request::new(LoginRequest { username, password });

        let response = self.client.login(request).await?;
        let result = response.into_inner();

        Ok(LoginResponseDto {
            username: result.username,
            token: result.token,
        })
    }

    pub async fn create_post(
        &mut self,
        title: String,
        content: String,
        token: Option<String>,
    ) -> Result<CreatePostResponseDto, BlogClientError> {
        let mut request = Request::new(CreatePostRequest { title, content });

        if let Some(token) = token {
            request.metadata_mut().insert(
                "authorization",
                format!("Bearer {}", token)
                    .parse()
                    .map_err(|_| BlogClientError::InvalidRequest("Invalid token".into()))?,
            );
        }

        let response = self.client.create_post(request).await?;
        let result = response.into_inner();

        Ok(CreatePostResponseDto {
            post: result.post.map(Into::into),
        })
    }

    pub async fn get_post(&mut self, id: i64) -> Result<GetPostResponseDto, BlogClientError> {
        let request = Request::new(GetPostRequest { id });

        let response = self.client.get_post(request).await?;
        let result = response.into_inner();

        Ok(GetPostResponseDto {
            post: result.post.map(Into::into),
        })
    }

    pub async fn update_post(
        &mut self,
        id: i64,
        title: String,
        content: String,
        token: Option<String>,
    ) -> Result<UpdatePostResponseDto, BlogClientError> {
        let mut request = Request::new(UpdatePostRequest { title, content, id });

        if let Some(token) = token {
            request.metadata_mut().insert(
                "authorization",
                format!("Bearer {}", token)
                    .parse()
                    .map_err(|_| BlogClientError::InvalidRequest("Invalid token".into()))?,
            );
        }

        let response = self.client.update_post(request).await?;
        let result = response.into_inner();

        Ok(UpdatePostResponseDto {
            post: result.post.map(Into::into),
        })
    }

    pub async fn delete_post(
        &mut self,
        id: i64,
        token: Option<String>,
    ) -> Result<DeletePostResponseDto, BlogClientError> {
        let mut request = Request::new(DeletePostRequest { id });

        if let Some(token) = token {
            request.metadata_mut().insert(
                "authorization",
                format!("Bearer {}", token)
                    .parse()
                    .map_err(|_| BlogClientError::InvalidRequest("Invalid token".into()))?,
            );
        }

        let _ = self.client.delete_post(request).await?;
        Ok(DeletePostResponseDto {})
    }

    pub async fn list_posts(
        &mut self,
        offset: Option<i32>,
        limit: Option<i32>,
    ) -> Result<ListPostsResponseDto, BlogClientError> {
        let request = Request::new(ListPostsRequest {
            offset: offset.unwrap_or(0),
            limit: limit.unwrap_or(10),
        });

        let response = self.client.list_posts(request).await?;
        let result = response.into_inner();

        Ok(ListPostsResponseDto {
            posts: result.posts.into_iter().map(Into::into).collect(),
        })
    }
}
