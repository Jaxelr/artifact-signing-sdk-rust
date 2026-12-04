use serde::{Deserialize, Serialize};
use uuid::Uuid;

/// Signature algorithms supported by the service.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub enum SignatureAlgorithm {
    RS256,
    RS384,
    RS512,
    PS256,
    PS384,
    PS512,
    ES256,
    ES384,
    ES512,
    ES256K,
    MLDSA44,
    MLDSA65,
    MLDSA87,
}

/// Status of a sign operation.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub enum Status {
    InProgress,
    Succeeded,
    Failed,
    TimedOut,
    NotFound,
    Running,
}

impl Status {
    /// Returns `true` if the operation has reached a terminal state.
    pub fn is_terminal(&self) -> bool {
        matches!(self, Status::Succeeded | Status::Failed | Status::TimedOut | Status::NotFound)
    }
}

/// A request to sign a digest.
#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct SignRequest {
    /// Signing algorithm to use.
    pub signature_algorithm: SignatureAlgorithm,

    /// Base64-encoded digest to sign.
    pub digest: String,

    /// Optional list of base64-encoded full file hashes.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub file_hash_list: Option<Vec<String>>,

    /// Optional list of base64-encoded authenticode hashes.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub authenticode_hash_list: Option<Vec<String>>,
}

impl SignRequest {
    /// Creates a new `SignRequest` with the required fields.
    pub fn new(signature_algorithm: SignatureAlgorithm, digest: impl Into<String>) -> Self {
        Self {
            signature_algorithm,
            digest: digest.into(),
            file_hash_list: None,
            authenticode_hash_list: None,
        }
    }

    /// Attaches a list of full file hashes.
    pub fn with_file_hash_list(mut self, hashes: Vec<String>) -> Self {
        self.file_hash_list = Some(hashes);
        self
    }

    /// Attaches a list of authenticode hashes.
    pub fn with_authenticode_hash_list(mut self, hashes: Vec<String>) -> Self {
        self.authenticode_hash_list = Some(hashes);
        self
    }
}

/// Status and result of a sign operation.
#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct SignStatus {
    /// Unique ID of the operation.
    pub operation_id: Uuid,

    /// Current status of the operation.
    pub status: Status,

    /// Base64-encoded signature (present when `status == Succeeded`).
    #[serde(skip_serializing_if = "Option::is_none")]
    pub signature: Option<String>,

    /// Base64-encoded signing certificate (present when `status == Succeeded`).
    #[serde(skip_serializing_if = "Option::is_none")]
    pub signing_certificate: Option<String>,
}

/// Details of an error returned by the API.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ErrorDetail {
    pub code: Option<String>,
    pub message: Option<String>,
    pub target: Option<String>,
}

/// Error response body returned by the API on non-success responses.
#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct ErrorResponse {
    pub error_detail: Option<ErrorDetail>,
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn status_is_terminal() {
        assert!(Status::Succeeded.is_terminal());
        assert!(Status::Failed.is_terminal());
        assert!(Status::TimedOut.is_terminal());
        assert!(Status::NotFound.is_terminal());
        assert!(!Status::InProgress.is_terminal());
        assert!(!Status::Running.is_terminal());
    }

    #[test]
    fn sign_request_builder() {
        let req = SignRequest::new(SignatureAlgorithm::RS256, "abc=")
            .with_file_hash_list(vec!["hash1=".to_string()])
            .with_authenticode_hash_list(vec!["ahash=".to_string()]);
        assert_eq!(req.signature_algorithm, SignatureAlgorithm::RS256);
        assert_eq!(req.digest, "abc=");
        assert!(req.file_hash_list.is_some());
        assert!(req.authenticode_hash_list.is_some());
    }

    #[test]
    fn sign_request_serializes_without_optional_fields() {
        let req = SignRequest::new(SignatureAlgorithm::ES256, "digest=");
        let json = serde_json::to_value(&req).unwrap();
        assert!(json.get("fileHashList").is_none());
        assert!(json.get("authenticodeHashList").is_none());
    }

    #[test]
    fn sign_status_round_trip() {
        let raw = r#"{
            "operationId": "76f60a30-d088-42e0-b16d-b76b88d3cbe1",
            "status": "Succeeded",
            "signature": "abc=",
            "signingCertificate": "def="
        }"#;
        let status: SignStatus = serde_json::from_str(raw).unwrap();
        assert_eq!(status.status, Status::Succeeded);
        assert!(status.signature.is_some());
    }
}
