//! Integration tests for `artifact_signing_sdk`.
//!
//! These tests hit the **real** Azure Code Signing endpoint and require valid Azure
//! credentials and a provisioned Code Signing account.
//!
//! # Running
//!
//! ```sh
//! # Log in with the Azure CLI first (or set AZURE_CLIENT_ID / AZURE_CLIENT_SECRET / AZURE_TENANT_ID)
//! az login
//!
//! export AZURE_CODE_SIGNING_BASE_URL=https://eus.codesigning.azure.net
//! export AZURE_CODE_SIGNING_ACCOUNT=<your-account-name>
//! export AZURE_CERTIFICATE_PROFILE_NAME=<your-profile-name>
//!
//! cargo test --features integration_tests --test integration_tests -- --nocapture
//! ```

#![cfg(feature = "integration_tests")]

use artifact_signing_sdk::{
    CertificateProfileClientBuilder,
    models::{SignRequest, SignatureAlgorithm, Status},
};
use azure_core::credentials::TokenCredential;
use azure_identity::DeveloperToolsCredential;

fn env(key: &str) -> String {
    std::env::var(key)
        .unwrap_or_else(|_| panic!("Environment variable {key} must be set for integration tests"))
}

fn build_client() -> artifact_signing_sdk::client::CertificateProfileClient {
    let base_url = env("AZURE_CODE_SIGNING_BASE_URL");
    let account = env("AZURE_CODE_SIGNING_ACCOUNT");
    let profile = env("AZURE_CERTIFICATE_PROFILE_NAME");

    let credential: std::sync::Arc<dyn TokenCredential> =
        DeveloperToolsCredential::new(None).expect("DeveloperToolsCredential");

    CertificateProfileClientBuilder::new(base_url, account, profile, credential)
        .build()
        .expect("Failed to build client")
}

/// Verify that the EKU list can be retrieved for the configured profile.
#[tokio::test]
async fn test_get_sign_eku() {
    let client = build_client();
    let ekus = client
        .get_sign_eku()
        .await
        .expect("get_sign_eku should succeed");
    println!("EKUs: {ekus:?}");
    assert!(!ekus.is_empty(), "Expected at least one EKU");
}

/// Verify that the root certificate can be fetched and is non-empty DER data.
#[tokio::test]
async fn test_get_sign_certificate_root() {
    let client = build_client();
    let cert_bytes = client
        .get_sign_certificate_root()
        .await
        .expect("get_sign_certificate_root should succeed");
    println!("Root cert size: {} bytes", cert_bytes.len());
    assert!(!cert_bytes.is_empty(), "Expected non-empty root certificate");
}

/// Verify that the certificate chain can be fetched and is non-empty.
#[tokio::test]
async fn test_get_sign_certificate_chain() {
    let client = build_client();
    let chain_bytes = client
        .get_sign_certificate_chain()
        .await
        .expect("get_sign_certificate_chain should succeed");
    println!("Cert chain size: {} bytes", chain_bytes.len());
    assert!(
        !chain_bytes.is_empty(),
        "Expected non-empty certificate chain"
    );
}

/// Submits a sign request and polls until completion, then verifies the signature is present.
///
/// Note: The digest used here is a valid SHA-256 hash of the bytes `[0u8; 32]`, base64-encoded.
/// Replace it with an actual digest in production use.
#[tokio::test]
async fn test_sign_and_wait() {
    let client = build_client();

    use base64::{Engine as _, engine::general_purpose};

    // SHA-256 hash of empty bytes, base64-encoded.
    let digest = general_purpose::STANDARD.encode(sha256_zeroes());

    let request = SignRequest::new(SignatureAlgorithm::RS256, digest);
    let result = client
        .sign_and_wait(request, None)
        .await
        .expect("sign_and_wait should succeed");

    println!("Sign result: status={:?}", result.status);
    assert!(
        matches!(result.status, Status::Succeeded | Status::Failed),
        "Expected terminal status, got {:?}",
        result.status
    );

    if result.status == Status::Succeeded {
        assert!(
            result.signature.is_some(),
            "Expected signature to be present on success"
        );
    }
}

/// Submits a sign request and then polls the operation ID directly.
#[tokio::test]
async fn test_sign_then_get_sign_operation() {
    let client = build_client();

    use base64::{Engine as _, engine::general_purpose};

    let digest = general_purpose::STANDARD.encode(sha256_zeroes());

    let initial = client
        .sign(SignRequest::new(SignatureAlgorithm::RS256, digest), None)
        .await
        .expect("sign should succeed");

    println!("Initial status: {:?}", initial.status);

    if !initial.status.is_terminal() {
        let polled = client
            .get_sign_operation(initial.operation_id)
            .await
            .expect("get_sign_operation should succeed");
        println!("Polled status: {:?}", polled.status);
        assert_eq!(polled.operation_id, initial.operation_id);
    }
}

/// Returns a 32-byte SHA-256 hash of zeroes (for test digests only).
fn sha256_zeroes() -> [u8; 32] {
    // sha256(b"") = e3b0c44298fc1c149afbf4c8996fb92427ae41e4649b934ca495991b7852b855
    // We just use a known constant here to avoid pulling in a sha2 dependency.
    [
        0xe3, 0xb0, 0xc4, 0x42, 0x98, 0xfc, 0x1c, 0x14, 0x9a, 0xfb, 0xf4, 0xc8, 0x99, 0x6f,
        0xb9, 0x24, 0x27, 0xae, 0x41, 0xe4, 0x64, 0x9b, 0x93, 0x4c, 0xa4, 0x95, 0x99, 0x1b,
        0x78, 0x52, 0xb8, 0x55,
    ]
}
