use std::sync::Arc;

use azure_core::credentials::TokenCredential;
use reqwest::{header, Client};
use url::Url;

use crate::error::{Error, Result};

pub(crate) const API_VERSION: &str = "2022-06-15-preview";
const AAD_SCOPE: &str = "https://codesigning.azure.net/.default";

/// Builder for [`CertificateProfileClient`].
pub struct CertificateProfileClientBuilder {
    base_url: String,
    code_signing_account_name: String,
    certificate_profile_name: String,
    credential: Arc<dyn TokenCredential>,
}

impl CertificateProfileClientBuilder {
    /// Creates a new builder.
    ///
    /// # Parameters
    /// - `base_url`: The provisioned endpoint, e.g. `https://eus.codesigning.azure.net`.
    /// - `code_signing_account_name`: Name of the Code Signing account.
    /// - `certificate_profile_name`: Name of the certificate profile.
    /// - `credential`: An AAD credential that can supply tokens for the
    ///   `https://codesigning.azure.net/.default` scope.
    pub fn new(
        base_url: impl Into<String>,
        code_signing_account_name: impl Into<String>,
        certificate_profile_name: impl Into<String>,
        credential: Arc<dyn TokenCredential>,
    ) -> Self {
        Self {
            base_url: base_url.into(),
            code_signing_account_name: code_signing_account_name.into(),
            certificate_profile_name: certificate_profile_name.into(),
            credential,
        }
    }

    /// Builds the [`CertificateProfileClient`].
    pub fn build(self) -> Result<CertificateProfileClient> {
        // Validate and normalize the base URL (no trailing slash).
        let base_url = self.base_url.trim_end_matches('/').to_string();
        let _: Url = Url::parse(&base_url)?; // validate

        let http_client = Client::builder()
            .build()
            .map_err(Error::Http)?;

        Ok(CertificateProfileClient {
            base_url,
            code_signing_account_name: self.code_signing_account_name,
            certificate_profile_name: self.certificate_profile_name,
            credential: self.credential,
            http_client,
        })
    }
}

/// Client for the Azure Code Signing `CertificateProfile` API.
///
/// Create an instance via [`CertificateProfileClientBuilder`].
#[derive(Clone)]
pub struct CertificateProfileClient {
    pub(crate) base_url: String,
    pub(crate) code_signing_account_name: String,
    pub(crate) certificate_profile_name: String,
    pub(crate) credential: Arc<dyn TokenCredential>,
    pub(crate) http_client: Client,
}

impl CertificateProfileClient {
    /// Returns the base path shared by all operations, e.g.:
    /// `/codesigningaccounts/{account}/certificateprofiles/{profile}/sign`
    pub(crate) fn sign_base_path(&self) -> String {
        format!(
            "{}/codesigningaccounts/{}/certificateprofiles/{}/sign",
            self.base_url,
            self.code_signing_account_name,
            self.certificate_profile_name
        )
    }

    /// Fetches a bearer token for the Code Signing scope.
    pub(crate) async fn bearer_token(&self) -> Result<String> {
        let token = self
            .credential
            .get_token(&[AAD_SCOPE], None)
            .await
            .map_err(|e| Error::Auth(e.to_string()))?;
        Ok(token.token.secret().to_string())
    }

    /// Attaches the `Authorization: Bearer …` header to a request builder.
    pub(crate) async fn authorize(
        &self,
        builder: reqwest::RequestBuilder,
    ) -> Result<reqwest::RequestBuilder> {
        let token = self.bearer_token().await?;
        Ok(builder.header(header::AUTHORIZATION, format!("Bearer {token}")))
    }
}

#[cfg(test)]
pub(crate) mod test_helpers {
    use azure_core::credentials::{AccessToken, TokenCredential, TokenRequestOptions};
    use azure_core::error::Result as AzureResult;
    use std::sync::Arc;
    use typespec_client_core::time::OffsetDateTime;

    use super::CertificateProfileClientBuilder;
    use crate::client::CertificateProfileClient;

    /// A no-op credential that always returns a static token – suitable for unit tests
    /// that mock the HTTP layer with wiremock.
    #[derive(Debug)]
    pub(crate) struct StaticTokenCredential(pub(crate) String);

    #[async_trait::async_trait]
    impl TokenCredential for StaticTokenCredential {
        async fn get_token(
            &self,
            _scopes: &[&str],
            _options: Option<TokenRequestOptions<'_>>,
        ) -> AzureResult<AccessToken> {
            Ok(AccessToken::new(
                self.0.clone(),
                OffsetDateTime::now_utc(),
            ))
        }
    }

    /// Builds a test client pointing at the given base URL with a static bearer token.
    pub(crate) fn test_client(
        base_url: &str,
        account: &str,
        profile: &str,
    ) -> CertificateProfileClient {
        CertificateProfileClientBuilder::new(
            base_url,
            account,
            profile,
            Arc::new(StaticTokenCredential("test-token".to_string())),
        )
        .build()
        .expect("test client build")
    }
}
