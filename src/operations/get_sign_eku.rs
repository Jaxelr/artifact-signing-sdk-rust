use crate::client::{CertificateProfileClient, API_VERSION};
use crate::error::{Error, Result};
use crate::models::ErrorResponse;

impl CertificateProfileClient {
    /// Gets the list of EKUs (Extended Key Usages) defined for the account and profile.
    pub async fn get_sign_eku(&self) -> Result<Vec<String>> {
        let url = format!(
            "{}/eku?api-version={API_VERSION}",
            self.sign_base_path()
        );

        let builder = self.http_client.get(&url);
        let builder = self.authorize(builder).await?;
        let response = builder.send().await?;
        let status = response.status();

        if status.is_success() {
            let ekus: Vec<String> = response.json().await?;
            Ok(ekus)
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
    async fn get_sign_eku_returns_eku_list() {
        let server = MockServer::start().await;

        Mock::given(method("GET"))
            .and(path("/codesigningaccounts/acct/certificateprofiles/prof/sign/eku"))
            .and(query_param("api-version", API_VERSION))
            .respond_with(ResponseTemplate::new(200).set_body_json(
                serde_json::json!(["1.3.6.1.5.5.7.3.3", "1.3.6.1.4.1.311.10.3.6"]),
            ))
            .mount(&server)
            .await;

        let client = test_client(&server.uri(), "acct", "prof");
        let ekus = client.get_sign_eku().await.unwrap();

        assert_eq!(ekus.len(), 2);
        assert_eq!(ekus[0], "1.3.6.1.5.5.7.3.3");
    }

    #[tokio::test]
    async fn get_sign_eku_returns_error_on_failure() {
        let server = MockServer::start().await;

        Mock::given(method("GET"))
            .respond_with(ResponseTemplate::new(500))
            .mount(&server)
            .await;

        let client = test_client(&server.uri(), "acct", "prof");
        let err = client.get_sign_eku().await.unwrap_err();
        assert!(matches!(
            err,
            crate::error::Error::Api { status_code: 500, .. }
        ));
    }
}
