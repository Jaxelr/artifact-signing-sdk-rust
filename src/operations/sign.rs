use std::time::Duration;

use reqwest::StatusCode;

use crate::client::{CertificateProfileClient, API_VERSION};
use crate::error::{Error, Result};
use crate::models::{ErrorResponse, SignRequest, SignStatus};

/// Optional headers that can be attached to a sign request.
#[derive(Debug, Default, Clone)]
pub struct SignOptions {
    /// Optional correlation ID provided by the caller.
    pub correlation_id: Option<String>,
    /// Optional client version string.
    pub client_version: Option<String>,
    /// Optional certificate thumbprint from an existing leaf certificate.
    pub certificate_thumbprint: Option<String>,
}

/// Default interval between polling attempts in `sign_and_wait`.
const DEFAULT_POLL_INTERVAL: Duration = Duration::from_secs(2);
/// Maximum number of polling attempts before giving up.
const MAX_POLL_ATTEMPTS: u32 = 60;

impl CertificateProfileClient {
    /// Initiates a sign operation and returns the initial [`SignStatus`] (HTTP 202).
    ///
    /// Use [`sign_and_wait`](CertificateProfileClient::sign_and_wait) if you want to
    /// block until the operation reaches a terminal state.
    pub async fn sign(
        &self,
        request: SignRequest,
        options: Option<SignOptions>,
    ) -> Result<SignStatus> {
        let url = format!("{}?api-version={API_VERSION}", self.sign_base_path());

        let mut builder = self.http_client.post(&url).json(&request);
        builder = self.authorize(builder).await?;

        if let Some(opts) = options {
            if let Some(v) = opts.correlation_id {
                builder = builder.header("x-correlation-id", v);
            }
            if let Some(v) = opts.client_version {
                builder = builder.header("client-version", v);
            }
            if let Some(v) = opts.certificate_thumbprint {
                builder = builder.header("certificate-thumbprint", v);
            }
        }

        let response = builder.send().await?;
        let status = response.status();

        if status == StatusCode::ACCEPTED || status.is_success() {
            let body: SignStatus = response.json().await?;
            Ok(body)
        } else {
            let error_body: Option<ErrorResponse> = response.json().await.ok();
            Err(Error::Api {
                status_code: status.as_u16(),
                body: error_body,
            })
        }
    }

    /// Initiates a sign operation and polls until it reaches a terminal state.
    ///
    /// Polls [`get_sign_operation`](CertificateProfileClient::get_sign_operation) with
    /// `DEFAULT_POLL_INTERVAL` between attempts, up to `MAX_POLL_ATTEMPTS` times.
    pub async fn sign_and_wait(
        &self,
        request: SignRequest,
        options: Option<SignOptions>,
    ) -> Result<SignStatus> {
        let initial = self.sign(request, options).await?;

        if initial.status.is_terminal() {
            return Ok(initial);
        }

        let operation_id = initial.operation_id;
        let mut attempts = 0u32;

        loop {
            tokio::time::sleep(DEFAULT_POLL_INTERVAL).await;
            let status = self.get_sign_operation(operation_id).await?;

            if status.status.is_terminal() {
                return Ok(status);
            }

            attempts += 1;
            if attempts >= MAX_POLL_ATTEMPTS {
                return Err(Error::Api {
                    status_code: 408, // Request Timeout
                    body: None,
                });
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::client::test_helpers::test_client;
    use crate::client::API_VERSION;
    use crate::models::{SignatureAlgorithm, Status};
    use uuid::Uuid;
    use wiremock::matchers::{header, header_exists, method, path, query_param};
    use wiremock::{Mock, MockServer, ResponseTemplate};

    fn make_sign_status(status: &str) -> serde_json::Value {
        serde_json::json!({
            "operationId": Uuid::new_v4().to_string(),
            "status": status
        })
    }

    #[tokio::test]
    async fn sign_returns_sign_status_on_202() {
        let server = MockServer::start().await;

        Mock::given(method("POST"))
            .and(path("/codesigningaccounts/acct/certificateprofiles/prof/sign"))
            .and(query_param("api-version", API_VERSION))
            .and(header_exists("Authorization"))
            .respond_with(
                ResponseTemplate::new(202).set_body_json(make_sign_status("InProgress")),
            )
            .mount(&server)
            .await;

        let client = test_client(&server.uri(), "acct", "prof");
        let req = SignRequest::new(SignatureAlgorithm::RS256, "digest==");
        let result = client.sign(req, None).await.unwrap();

        assert_eq!(result.status, Status::InProgress);
    }

    #[tokio::test]
    async fn sign_propagates_optional_headers() {
        let server = MockServer::start().await;

        Mock::given(method("POST"))
            .and(header("x-correlation-id", "corr-123"))
            .and(header("client-version", "1.0"))
            .respond_with(
                ResponseTemplate::new(202).set_body_json(make_sign_status("InProgress")),
            )
            .mount(&server)
            .await;

        let client = test_client(&server.uri(), "acct", "prof");
        let opts = SignOptions {
            correlation_id: Some("corr-123".to_string()),
            client_version: Some("1.0".to_string()),
            ..Default::default()
        };
        client
            .sign(SignRequest::new(SignatureAlgorithm::ES256, "d="), Some(opts))
            .await
            .unwrap();
    }

    #[tokio::test]
    async fn sign_returns_error_on_4xx() {
        let server = MockServer::start().await;

        Mock::given(method("POST"))
            .respond_with(ResponseTemplate::new(400).set_body_json(serde_json::json!({
                "errorDetail": { "code": "BadRequest", "message": "bad" }
            })))
            .mount(&server)
            .await;

        let client = test_client(&server.uri(), "acct", "prof");
        let req = SignRequest::new(SignatureAlgorithm::RS256, "d=");
        let err = client.sign(req, None).await.unwrap_err();

        assert!(matches!(err, Error::Api { status_code: 400, .. }));
    }

    #[tokio::test]
    async fn sign_and_wait_returns_immediately_when_already_succeeded() {
        let server = MockServer::start().await;

        Mock::given(method("POST"))
            .respond_with(ResponseTemplate::new(202).set_body_json(serde_json::json!({
                "operationId": Uuid::new_v4().to_string(),
                "status": "Succeeded",
                "signature": "sig="
            })))
            .mount(&server)
            .await;

        let client = test_client(&server.uri(), "acct", "prof");
        let result = client
            .sign_and_wait(SignRequest::new(SignatureAlgorithm::RS256, "d="), None)
            .await
            .unwrap();

        assert_eq!(result.status, Status::Succeeded);
    }
}
