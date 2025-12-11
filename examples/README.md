# Aikido API Client Examples

This directory contains example code demonstrating how to use the Aikido API client library.

## Prerequisites

Before running these examples, you'll need:

1. **CI API Key** (for CI pipeline examples): Get from https://app.aikido.dev/settings/integrations/continuous-integration
2. **OAuth2 Credentials** (for Public API examples): Get from https://app.aikido.dev/settings/integrations/api/aikido/rest

## Examples

### CI Pipeline Integration (`ci_pipeline.rs`)

Demonstrates how to run a differential security scan in a CI/CD pipeline.

```bash
export AIKIDO_API_KEY="your-api-key"
cargo run --example ci_pipeline -- <repository_id> <base_commit> <head_commit>
```

**Use case**: Run security scans on pull requests to catch new vulnerabilities before merging.

### Release Gate (`release_gate.rs`)

Demonstrates how to use Aikido as a deployment gate.

```bash
export AIKIDO_API_KEY="your-api-key"
cargo run --example release_gate -- <repository_id> <commit_sha>
```

**Use case**: Block releases when there are unresolved security issues.

### Upload SBOM (`upload_sbom.rs`)

Demonstrates how to upload a Software Bill of Materials for container scanning.

```bash
# First, generate an SBOM with Syft
syft my-image:latest -o json > sbom.json

# Then upload it
export AIKIDO_API_KEY="your-api-key"
cargo run --example upload_sbom -- <repository_id> sbom.json my-image
```

**Use case**: Scan container images for vulnerabilities using their SBOM.

### Public API Client (`public_api_client.rs`)

Demonstrates how to use the Public API to access workspace data.

```bash
export AIKIDO_CLIENT_ID="your-client-id"
export AIKIDO_CLIENT_SECRET="your-client-secret"
cargo run --example public_api_client
```

**Use case**: Build dashboards, integrations, or automation tools that access Aikido data.

### Compliance Check (`compliance_check.rs`)

Demonstrates how to check compliance status for SOC2, ISO 27001, and NIS2.

```bash
export AIKIDO_CLIENT_ID="your-client-id"
export AIKIDO_CLIENT_SECRET="your-client-secret"
cargo run --example compliance_check
```

**Use case**: Monitor compliance scores and integrate with reporting tools.

## Exit Codes

All CI examples use consistent exit codes:

| Code | Meaning |
|------|---------|
| 0 | Success - scan passed or command completed |
| 1 | Error - API unavailable, invalid arguments, etc. |
| 10 | Gate failed - security issues found that block the build |

## Integration Tips

### GitHub Actions

```yaml
- name: Security Scan
  env:
    AIKIDO_API_KEY: ${{ secrets.AIKIDO_API_KEY }}
  run: |
    cargo run --example ci_pipeline -- \
      ${{ github.event.repository.id }} \
      ${{ github.event.pull_request.base.sha }} \
      ${{ github.sha }}
```

### Jenkins

```groovy
stage('Security Scan') {
    environment {
        AIKIDO_API_KEY = credentials('aikido-api-key')
    }
    steps {
        sh '''
            cargo run --example release_gate -- \
              ${REPO_ID} ${GIT_COMMIT}
        '''
    }
}
```

### GitLab CI

```yaml
security_scan:
  script:
    - export AIKIDO_API_KEY=$AIKIDO_API_KEY
    - cargo run --example ci_pipeline -- $CI_PROJECT_ID $CI_MERGE_REQUEST_DIFF_BASE_SHA $CI_COMMIT_SHA
  only:
    - merge_requests
```

## Library Usage

To use the library directly in your own Rust project:

```toml
[dependencies]
aikido-api-client = "2.0"
tokio = { version = "1", features = ["full"] }
```

```rust
use aikido_api_client::api::AikidoClient;
use aikido_api_client::public_api::PublicApiClient;

// CI API
let ci_client = AikidoClient::new("your-api-key");

// Public API
let mut public_client = PublicApiClient::new("client-id", "client-secret");
```

## Support

- Documentation: https://help.aikido.dev
- API Reference: https://apidocs.aikido.dev
- Email: support@aikido.dev
