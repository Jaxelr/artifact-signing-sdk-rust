use crate::models::ErrorResponse;
use thiserror::Error;

/// All errors that can be returned by the `artifact_signing_sdk`.
#[derive(Debug, Error)]
pub enum Error {
    /// An HTTP transport error (network, timeout, TLS, …).
    #[error("HTTP error: {0}")]
    Http(#[from] reqwest::Error),

    /// The response body could not be deserialized.
    #[error("JSON deserialization error: {0}")]
    Json(#[from] serde_json::Error),

    /// The server returned a non-success HTTP status code.
    #[error("API error (HTTP {status_code}): {body:?}")]
    Api {
        status_code: u16,
        body: Option<ErrorResponse>,
    },

    /// An error obtaining an Azure AD access token.
    #[error("Authentication error: {0}")]
    Auth(String),

    /// A URL could not be constructed (bad base URL, etc.).
    #[error("URL error: {0}")]
    Url(#[from] url::ParseError),
}

/// Convenience alias used throughout the crate.
pub type Result<T> = std::result::Result<T, Error>;
