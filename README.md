# Artifact Signing SDK for Rust

A Rust SDK for the [Azure Code Signing](https://learn.microsoft.com/azure/trusted-signing/) (Trusted Signing) service. This library wraps the [CertificateProfile REST API](https://learn.microsoft.com/rest/api/codesigning/) and provides an ergonomic async client for signing artifacts, polling for results, and retrieving certificate information.

## Features

- Submit signing requests using a wide range of signature algorithms (RSA, ECDSA, PSS)
- Poll for signing operation status automatically with `sign_and_wait`
- Retrieve Extended Key Usages (EKUs), root certificates, and certificate chains
- Pluggable Azure credential support via [`azure_identity`](https://crates.io/crates/azure_identity)
- Full async/await support via [Tokio](https://tokio.rs)

## Prerequisites

- Rust 1.70 or later
- An [Azure Trusted Signing](https://learn.microsoft.com/azure/trusted-signing/quickstart) account, code signing account, and certificate profile
- Azure credentials (service principal, managed identity, or developer tools credential)

## Installation

Add the following to your `Cargo.toml`:

```toml
[dependencies]
artifact_signing_sdk = { git = "https://github.com/Jaxelr/artifact-signing-sdk-rust" }
tokio = { version = "1", features = ["full"] }
azure_identity = "0.33"
```

## Authentication

The SDK accepts any credential that implements [`azure_core::credentials::TokenCredential`](https://docs.rs/azure_core/latest/azure_core/credentials/trait.TokenCredential.html). The examples below use [`DeveloperToolsCredential`](https://docs.rs/azure_identity/latest/azure_identity/struct.DeveloperToolsCredential.html), which automatically picks up credentials from the Azure CLI, Visual Studio Code, and other local developer tools.

For production workloads, consider using a [managed identity](https://learn.microsoft.com/azure/active-directory/managed-identities-azure-resources/overview) or a [service principal with client secret/certificate](https://learn.microsoft.com/azure/active-directory/develop/app-objects-and-service-principals).

```rust
use std::sync::Arc;
use azure_core::credentials::TokenCredential;
use azure_identity::DeveloperToolsCredential;

let credential: Arc<dyn TokenCredential> =
    DeveloperToolsCredential::new(None).expect("failed to create developer credential");
```

## Quick Start

```rust
use std::sync::Arc;
use azure_core::credentials::TokenCredential;
use azure_identity::DeveloperToolsCredential;
use artifact_signing_sdk::{
    CertificateProfileClientBuilder,
    models::{SignRequest, SignatureAlgorithm},
};

#[tokio::main]
async fn main() -> artifact_signing_sdk::error::Result<()> {
    // 1. Create a credential
    let credential: Arc<dyn TokenCredential> =
        DeveloperToolsCredential::new(None).expect("failed to create developer credential");

    // 2. Build the client
    let client = CertificateProfileClientBuilder::new(
        "https://eus.codesigning.azure.net", // base URL for your region
        "my-account",                         // code signing account name
        "my-profile",                         // certificate profile name
        credential,
    )
    .build()?;

    // 3. Create a sign request with a base64-encoded SHA-256 digest
    // Replace this with your actual base64-encoded digest, e.g. using the `base64` crate:
    //   use base64::{engine::general_purpose, Engine};
    //   let digest = general_purpose::STANDARD.encode(sha256_bytes_of_your_file);
    let digest = "base64-encoded-sha256-digest==".to_string();
    let request = SignRequest::new(SignatureAlgorithm::RS256, digest);

    // 4. Submit the request and wait for the result
    let status = client.sign_and_wait(request, None).await?;

    println!("Operation ID : {}", status.operation_id);
    println!("Status       : {:?}", status.status);
    if let Some(sig) = &status.signature {
        println!("Signature    : {}", sig); // base64-encoded
    }

    Ok(())
}
```

## Usage

### Building the Client

```rust
use std::sync::Arc;
use azure_core::credentials::TokenCredential;
use azure_identity::DeveloperToolsCredential;
use artifact_signing_sdk::CertificateProfileClientBuilder;

let credential: Arc<dyn TokenCredential> =
    DeveloperToolsCredential::new(None).expect("failed to create developer credential");

let client = CertificateProfileClientBuilder::new(
    "https://eus.codesigning.azure.net",
    "my-signing-account",
    "my-certificate-profile",
    credential,
)
.build()?;
```

The base URL is region-specific. See the [Azure Trusted Signing regional endpoints](https://learn.microsoft.com/azure/trusted-signing/concept-trusted-signing-resources-roles#supported-regions) for a full list.

---

### Signing an Artifact

Use `sign` to submit a signing request and get the initial status. If the service returns a terminal status immediately, no polling is needed. Otherwise, use `get_sign_operation` to poll manually, or use [`sign_and_wait`](#sign-and-wait) to handle polling automatically.

```rust
use artifact_signing_sdk::models::{SignRequest, SignatureAlgorithm};
use artifact_signing_sdk::operations::sign::SignOptions;

let request = SignRequest::new(
    SignatureAlgorithm::RS256,
    "base64-encoded-sha256-digest==",
);

// Optional: attach extra metadata to the request
let options = SignOptions {
    correlation_id: Some("my-correlation-id".to_string()),
    client_version: Some("myapp/1.0".to_string()),
    certificate_thumbprint: None,
};

let status = client.sign(request, Some(options)).await?;
println!("Operation ID: {}", status.operation_id);
println!("Status: {:?}", status.status);
```

#### Supported Signature Algorithms

| Algorithm | Description |
|-----------|-------------|
| `RS256`   | RSASSA-PKCS1-v1_5 with SHA-256 |
| `RS384`   | RSASSA-PKCS1-v1_5 with SHA-384 |
| `RS512`   | RSASSA-PKCS1-v1_5 with SHA-512 |
| `PS256`   | RSASSA-PSS with SHA-256 |
| `PS384`   | RSASSA-PSS with SHA-384 |
| `PS512`   | RSASSA-PSS with SHA-512 |
| `ES256`   | ECDSA with P-256 and SHA-256 |
| `ES384`   | ECDSA with P-384 and SHA-384 |
| `ES512`   | ECDSA with P-521 and SHA-512 |
| `ES256K`  | ECDSA with secp256k1 and SHA-256 |

---

### Sign and Wait

`sign_and_wait` submits a signing request and automatically polls until the operation reaches a terminal state (Succeeded, Failed, TimedOut, or NotFound). It will poll up to 60 times with a 2-second interval before returning a timeout error.

```rust
use artifact_signing_sdk::models::{SignRequest, SignatureAlgorithm, Status};

let request = SignRequest::new(
    SignatureAlgorithm::ES256,
    "base64-encoded-sha256-digest==",
);

let status = client.sign_and_wait(request, None).await?;

match status.status {
    Status::Succeeded => {
        let signature = status.signature.expect("signature present on success");
        let cert = status.signing_certificate.expect("certificate present on success");
        println!("Signature (base64): {}", signature);
        println!("Certificate (base64): {}", cert);
    }
    Status::Failed => eprintln!("Signing failed"),
    Status::TimedOut => eprintln!("Signing timed out"),
    _ => eprintln!("Unexpected status: {:?}", status.status),
}
```

---

### Polling Manually

If you need custom polling logic (e.g., custom interval, progress reporting), use `sign` followed by `get_sign_operation`:

```rust
use artifact_signing_sdk::models::{SignRequest, SignatureAlgorithm};

let request = SignRequest::new(SignatureAlgorithm::RS256, "base64-digest==");
let initial = client.sign(request, None).await?;

if !initial.status.is_terminal() {
    loop {
        tokio::time::sleep(std::time::Duration::from_secs(3)).await;
        let current = client.get_sign_operation(initial.operation_id).await?;

        if current.status.is_terminal() {
            println!("Final status: {:?}", current.status);
            break;
        }
    }
}
```

---

### Signing with File Hashes and Authenticode Hashes

For scenarios that require providing file hashes (e.g., catalog signing) or Authenticode hashes alongside the primary digest, use the builder methods on `SignRequest`:

```rust
use artifact_signing_sdk::models::{SignRequest, SignatureAlgorithm};

let request = SignRequest::new(SignatureAlgorithm::RS256, "primary-digest-base64==")
    .with_file_hash_list(vec![
        "file-hash-1-base64==".to_string(),
        "file-hash-2-base64==".to_string(),
    ])
    .with_authenticode_hash_list(vec![
        "authenticode-hash-base64==".to_string(),
    ]);

let status = client.sign_and_wait(request, None).await?;
```

---

### Retrieving Extended Key Usages (EKUs)

EKUs describe the intended use of the signing certificate (e.g., code signing, lifetime signing).

```rust
let ekus = client.get_sign_eku().await?;
for eku in &ekus {
    println!("EKU OID: {}", eku);
}
// Example output:
// EKU OID: 1.3.6.1.5.5.7.3.3
// EKU OID: 1.3.6.1.4.1.311.10.3.6
```

---

### Retrieving the Root Certificate

Returns the DER-encoded root CA certificate for the certificate profile. You can write it to a file or parse it using a library such as [`x509-cert`](https://crates.io/crates/x509-cert).

```rust
use std::fs;

let root_cert_der = client.get_sign_certificate_root().await?;
fs::write("root_cert.der", &root_cert_der)?;
println!("Root certificate size: {} bytes", root_cert_der.len());
```

---

### Retrieving the Certificate Chain

Returns the full certificate chain in PKCS#7 / CMS format (DER-encoded). This is useful for verifying signatures and building trust chains.

```rust
use std::fs;

let chain_bytes = client.get_sign_certificate_chain().await?;
fs::write("cert_chain.p7b", &chain_bytes)?;
println!("Certificate chain size: {} bytes", chain_bytes.len());
```

---

## Error Handling

All SDK operations return `artifact_signing_sdk::error::Result<T>`, which is a type alias for `std::result::Result<T, artifact_signing_sdk::Error>`.

```rust
use artifact_signing_sdk::Error;

match client.sign_and_wait(request, None).await {
    Ok(status) => println!("Status: {:?}", status.status),
    Err(Error::Api { status_code, body }) => {
        eprintln!("API error {}", status_code);
        if let Some(err) = body {
            if let Some(detail) = err.error_detail {
                eprintln!("  Code   : {:?}", detail.code);
                eprintln!("  Message: {:?}", detail.message);
            }
        }
    }
    Err(Error::Auth(msg)) => eprintln!("Auth error: {}", msg),
    Err(Error::Http(e)) => eprintln!("HTTP error: {}", e),
    Err(Error::Json(e)) => eprintln!("JSON parse error: {}", e),
    Err(Error::Url(e)) => eprintln!("URL error: {}", e),
}
```

---

## Running Tests

### Unit Tests

Unit tests use [wiremock](https://crates.io/crates/wiremock) to mock HTTP responses and do not require Azure credentials:

```bash
cargo test
```

### Integration Tests

Integration tests require a real Azure Trusted Signing account. Set the following environment variables before running:

| Variable | Description | Example |
|----------|-------------|---------|
| `AZURE_CODE_SIGNING_BASE_URL` | Regional endpoint | `https://eus.codesigning.azure.net` |
| `AZURE_CODE_SIGNING_ACCOUNT` | Code signing account name | `my-account` |
| `AZURE_CERTIFICATE_PROFILE_NAME` | Certificate profile name | `my-profile` |

Ensure you are logged in with a tool that provides a valid credential (e.g., `az login`), then run:

```bash
cargo test --features integration_tests
```

---

## Related Resources

- [Azure Trusted Signing documentation](https://learn.microsoft.com/azure/trusted-signing/)
- [Trusted Signing quickstart](https://learn.microsoft.com/azure/trusted-signing/quickstart)
- [Azure Code Signing REST API reference](https://learn.microsoft.com/rest/api/codesigning/)
- [Trusted Signing supported regions](https://learn.microsoft.com/azure/trusted-signing/concept-trusted-signing-resources-roles#supported-regions)
- [Choosing the right signature algorithm](https://learn.microsoft.com/azure/trusted-signing/concept-trusted-signing-cert-management)
- [`azure_identity` crate (credential providers)](https://crates.io/crates/azure_identity)

## License

This project is licensed under the [MIT License](LICENSE).
