mod dto;
mod error;
mod grpc_client;
mod http_client;

use serde::Deserialize;

use crate::{
    dto::{
        CreatePostResponseDto, DeletePostResponseDto, GetPostResponseDto, ListPostsResponseDto,
        LoginResponseDto, RegisterResponseDto, UpdatePostResponseDto,
    },
    error::BlogClientError,
    grpc_client::GrpcClient,
    http_client::HttpClient,
};

pub mod blog {
    tonic::include_proto!("blog");
}

#[derive(Clone, PartialEq, Deserialize)]
pub enum Transport {
    Http(String),
    Grpc(String),
}

pub struct BlogClient {
    transport: Transport,
    http_client: Option<HttpClient>,
    grpc_client: Option<GrpcClient>,
    token: Option<String>,
}

impl BlogClient {
    fn grpc(&mut self) -> Result<&mut GrpcClient, BlogClientError> {
        self.grpc_client
            .as_mut()
            .ok_or(BlogClientError::InvalidRequest(
                "Grpc client not initialized".into(),
            ))
    }

    fn http(&mut self) -> Result<&mut HttpClient, BlogClientError> {
        self.http_client
            .as_mut()
            .ok_or(BlogClientError::InvalidRequest(
                "Http client not initialized".into(),
            ))
    }

    pub async fn new(transport: Transport) -> Result<Self, BlogClientError> {
        match &transport {
            Transport::Grpc(addr) => Ok(Self {
                grpc_client: Some(GrpcClient::connect(addr.into()).await?),
                transport,
                http_client: None,
                token: None,
            }),
            Transport::Http(addr) => Ok(Self {
                http_client: Some(HttpClient::new(addr.into())),
                transport,
                grpc_client: None,
                token: None,
            }),
        }
    }

    pub fn set_token(&mut self, token: String) {
        self.token = Some(token);
    }

    pub fn get_token(&self) -> Option<String> {
        self.token.clone()
    }

    pub async fn register(
        &mut self,
        username: String,
        email: String,
        password: String,
    ) -> Result<RegisterResponseDto, BlogClientError> {
        match self.transport {
            Transport::Grpc(_) => self.grpc()?.register(email, username, password).await,
            Transport::Http(_) => self.http()?.register(email, username, password).await,
        }
    }

    pub async fn login(
        &mut self,
        username: String,
        password: String,
    ) -> Result<LoginResponseDto, BlogClientError> {
        match self.transport {
            Transport::Grpc(_) => self.grpc()?.login(username, password).await,
            Transport::Http(_) => self.http()?.login(username, password).await,
        }
    }

    pub async fn get_post(&mut self, id: i64) -> Result<GetPostResponseDto, BlogClientError> {
        match self.transport {
            Transport::Grpc(_) => self.grpc()?.get_post(id).await,
            Transport::Http(_) => self.http()?.get_post(id).await,
        }
    }

    pub async fn create_post(
        &mut self,
        title: String,
        content: String,
    ) -> Result<CreatePostResponseDto, BlogClientError> {
        let token = self.token.clone();
        match self.transport {
            Transport::Grpc(_) => self.grpc()?.create_post(title, content, token).await,
            Transport::Http(_) => self.http()?.create_post(title, content, token).await,
        }
    }

    pub async fn update_post(
        &mut self,
        id: i64,
        title: String,
        content: String,
    ) -> Result<UpdatePostResponseDto, BlogClientError> {
        let token = self.token.clone();
        match self.transport {
            Transport::Grpc(_) => self.grpc()?.update_post(id, title, content, token).await,
            Transport::Http(_) => self.http()?.update_post(id, title, content, token).await,
        }
    }

    pub async fn delete_post(&mut self, id: i64) -> Result<DeletePostResponseDto, BlogClientError> {
        let token = self.token.clone();
        match self.transport {
            Transport::Grpc(_) => self.grpc()?.delete_post(id, token).await,
            Transport::Http(_) => self.http()?.delete_post(id, token).await,
        }
    }

    pub async fn list_posts(
        &mut self,
        limit: Option<i32>,
        offset: Option<i32>,
    ) -> Result<ListPostsResponseDto, BlogClientError> {
        match self.transport {
            Transport::Grpc(_) => self.grpc()?.list_posts(offset, limit).await,
            Transport::Http(_) => self.http()?.list_posts(offset, limit).await,
        }
    }
}

// pub trait Client {
//     async fn register(
//         &mut self,
//         username: String,
//         email: String,
//         password: String,
//     ) -> Result<RegisterResponse, Status>;
// async fn login(username: String, password: String) -> Result<AuthResponse, BlogClientError>;
// async fn get_token() -> Option<String>;
// async fn set_token(token: String) -> Result<(), BlogClientError>;
// async fn get_post(id: i64) -> Result<AuthResponse, BlogClientError>;
// async fn create_post(title: String, content: String) -> Result<AuthResponse, BlogClientError>;
// async fn update_post(
//     id: i64,
//     title: String,
//     content: String,
// ) -> Result<AuthResponse, BlogClientError>;
// async fn delete_post(id: i64) -> Result<AuthResponse, BlogClientError>;
// async fn list_posts(
//     limit: Option<i32>,
//     offset: Option<i32>,
// ) -> Result<AuthResponse, BlogClientError>;
// }
