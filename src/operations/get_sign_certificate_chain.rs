use crate::client::{CertificateProfileClient, API_VERSION};
use crate::error::{Error, Result};
use crate::models::ErrorResponse;

impl CertificateProfileClient {
    /// Gets the certificate chain for the account and profile.
    ///
    /// Returns the raw bytes of the chain (`application/pkcs7-mime` or
    /// `application/x-x509-ca-cert`).
    pub async fn get_sign_certificate_chain(&self) -> Result<Vec<u8>> {
        let url = format!(
            "{}/certchain?api-version={API_VERSION}",
            self.sign_base_path()
        );

        let builder = self.http_client.get(&url);
        let builder = self.authorize(builder).await?;
        let response = builder.send().await?;
        let status = response.status();

        if status.is_success() {
            let bytes = response.bytes().await?.to_vec();
            Ok(bytes)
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
    use wiremock::matchers::{method, path, query_param};
    use wiremock::{Mock, MockServer, ResponseTemplate};

    #[tokio::test]
    async fn get_sign_certificate_chain_returns_bytes() {
        let server = MockServer::start().await;
        let fake_chain = b"FAKE_PKCS7_CHAIN";

        Mock::given(method("GET"))
            .and(path(
                "/codesigningaccounts/acct/certificateprofiles/prof/sign/certchain",
            ))
            .and(query_param("api-version", API_VERSION))
            .respond_with(
                ResponseTemplate::new(200)
                    .set_body_bytes(fake_chain.as_ref())
                    .append_header("content-type", "application/pkcs7-mime"),
            )
            .mount(&server)
            .await;

        let client = test_client(&server.uri(), "acct", "prof");
        let bytes = client.get_sign_certificate_chain().await.unwrap();

        assert_eq!(bytes, fake_chain.as_ref());
    }

    #[tokio::test]
    async fn get_sign_certificate_chain_returns_error_on_failure() {
        let server = MockServer::start().await;

        Mock::given(method("GET"))
            .respond_with(ResponseTemplate::new(503).set_body_json(serde_json::json!({
                "errorDetail": { "code": "ServiceUnavailable", "message": "service down" }
            })))
            .mount(&server)
            .await;

        let client = test_client(&server.uri(), "acct", "prof");
        let err = client.get_sign_certificate_chain().await.unwrap_err();
        assert!(matches!(
            err,
            crate::error::Error::Api { status_code: 503, .. }
        ));
    }
}
