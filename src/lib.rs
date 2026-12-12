//! # artifact_signing_sdk
//!
//! A Rust client library for the **Azure Code Signing** (CertificateProfile) service.
//!
//! ## Operations
//!
//! | Method | Description |
//! |---|---|
//! | [`sign`](client::CertificateProfileClient::sign) | Initiate a sign operation (returns HTTP 202) |
//! | [`sign_and_wait`](client::CertificateProfileClient::sign_and_wait) | Initiate and poll until complete |
//! | [`get_sign_operation`](client::CertificateProfileClient::get_sign_operation) | Poll the status of an existing sign operation |
//! | [`get_sign_eku`](client::CertificateProfileClient::get_sign_eku) | List EKUs for the profile |
//! | [`get_sign_certificate_root`](client::CertificateProfileClient::get_sign_certificate_root) | Fetch the root certificate (DER) |
//! | [`get_sign_certificate_chain`](client::CertificateProfileClient::get_sign_certificate_chain) | Fetch the certificate chain (PKCS7 / DER) |
//!
//! ## Quick start
//!
//! ```no_run
//! use std::sync::Arc;
//! use azure_core::credentials::TokenCredential;
//! use azure_identity::DeveloperToolsCredential;
//! use artifact_signing_sdk::{
//!     CertificateProfileClientBuilder,
//!     models::{SignRequest, SignatureAlgorithm},
//! };
//!
//! #[tokio::main]
//! async fn main() -> artifact_signing_sdk::error::Result<()> {
//!     // DeveloperToolsCredential::new() returns Arc<DeveloperToolsCredential>;
//!     // annotate as Arc<dyn TokenCredential> to allow trait-object coercion.
//!     let credential: Arc<dyn TokenCredential> = DeveloperToolsCredential::new(None).unwrap();
//!
//!     let client = CertificateProfileClientBuilder::new(
//!         "https://eus.codesigning.azure.net",
//!         "my-account",
//!         "my-profile",
//!         credential,
//!     )
//!     .build()?;
//!
//!     let request = SignRequest::new(SignatureAlgorithm::RS256, "base64-encoded-digest==");
//!     let status = client.sign_and_wait(request, None).await?;
//!     println!("Signature: {:?}", status.signature);
//!     Ok(())
//! }
//! ```

pub mod client;
pub mod error;
pub mod models;
pub(crate) mod operations;

pub use client::{CertificateProfileClient, CertificateProfileClientBuilder};
pub use error::Error;
pub use operations::sign::SignOptions;
