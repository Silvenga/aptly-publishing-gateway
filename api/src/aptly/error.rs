use thiserror::Error;

#[derive(Debug, Error)]
pub enum AptlyError {
    #[error("http request failed: {0}")]
    Request(#[from] reqwest::Error),
    #[error("invalid url: {0}")]
    InvalidUrl(#[from] url::ParseError),
    #[error("aptly api returned status {status}: {body}")]
    ApiStatus { status: u16, body: String },
}
