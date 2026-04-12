#[derive(thiserror::Error, Debug)]
pub enum BlogClientError {
    #[error("Invalid request: {0}")]
    InvalidRequest(String),
    #[error("Transport error: {0}")]
    Transport(#[from] tonic::transport::Error),
    #[error("Transport error: {0}")]
    TransportStatus(#[from] tonic::Status),
    #[error("HTTP error: {0}")]
    Http(#[from] reqwest::Error),
}
