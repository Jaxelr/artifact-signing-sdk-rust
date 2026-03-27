use uuid::Uuid;

use crate::client::{CertificateProfileClient, API_VERSION};
use crate::error::{Error, Result};
use crate::models::{ErrorResponse, SignStatus};

impl CertificateProfileClient {
    /// Gets the current status of a sign operation by its ID.
    pub async fn get_sign_operation(&self, operation_id: Uuid) -> Result<SignStatus> {
        let url = format!(
            "{}/{}?api-version={API_VERSION}",
            self.sign_base_path(),
            operation_id
        );

        let builder = self.http_client.get(&url);
        let builder = self.authorize(builder).await?;
        let response = builder.send().await?;
        let status = response.status();

        if status.is_success() {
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
}

#[cfg(test)]
mod tests {
    use crate::client::test_helpers::test_client;
    use crate::client::API_VERSION;
    use crate::models::Status;
    use uuid::Uuid;
    use wiremock::matchers::{method, path, query_param};
    use wiremock::{Mock, MockServer, ResponseTemplate};

    #[tokio::test]
    async fn get_sign_operation_parses_sign_status() {
        let server = MockServer::start().await;
        let op_id = Uuid::new_v4();

        Mock::given(method("GET"))
            .and(path(format!(
                "/codesigningaccounts/acct/certificateprofiles/prof/sign/{op_id}"
            )))
            .and(query_param("api-version", API_VERSION))
            .respond_with(ResponseTemplate::new(200).set_body_json(serde_json::json!({
                "operationId": op_id.to_string(),
                "status": "Succeeded",
                "signature": "abc=",
                "signingCertificate": "cert="
            })))
            .mount(&server)
            .await;

        let client = test_client(&server.uri(), "acct", "prof");
        let result = client.get_sign_operation(op_id).await.unwrap();

        assert_eq!(result.operation_id, op_id);
        assert_eq!(result.status, Status::Succeeded);
        assert!(result.signature.is_some());
    }

    #[tokio::test]
    async fn get_sign_operation_returns_error_on_404() {
        let server = MockServer::start().await;
        let op_id = Uuid::new_v4();

        Mock::given(method("GET"))
            .respond_with(ResponseTemplate::new(404).set_body_json(serde_json::json!({
                "errorDetail": { "code": "NotFound", "message": "op not found" }
            })))
            .mount(&server)
            .await;

        let client = test_client(&server.uri(), "acct", "prof");
        let err = client.get_sign_operation(op_id).await.unwrap_err();
        assert!(matches!(
            err,
            crate::error::Error::Api { status_code: 404, .. }
        ));
    }
}
