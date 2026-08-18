#[derive(Debug, thiserror::Error)]
pub enum ApiError {
    #[error("missing authorization header")]
    MissingAuth,
    #[error("invalid authorization scheme, expected Bearer")]
    InvalidScheme,
    #[error("invalid api key")]
    InvalidKey,
    #[error("key scope does not cover distribution")]
    ScopeDenied,
}
