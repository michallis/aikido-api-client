# Aikido API Client - Rust Implementation

## Overview

This is a comprehensive Rust CLI client and library for the Aikido Security API. It supports both:
- **CI API**: Pipeline integration for security scans (ported from [TypeScript version](https://github.com/AikidoSec/ci-api-client))
- **Public API**: Full workspace management via OAuth2 (from [API docs](https://apidocs.aikido.dev/))

## Project Structure

```
.
├── Cargo.toml              # Rust dependencies and project metadata
├── README.md               # User documentation
├── .gitignore              # Rust-specific ignores
├── examples/               # Implementation examples
│   ├── README.md           # Examples documentation
│   ├── ci_pipeline.rs      # CI/CD pipeline integration
│   ├── release_gate.rs     # Release gating workflow
│   ├── upload_sbom.rs      # SBOM upload for containers
│   ├── public_api_client.rs # Public API usage
│   └── compliance_check.rs # Compliance status checking
└── src/
    ├── lib.rs              # Library exports with documentation
    ├── main.rs             # CLI entry point with clap argument parsing
    ├── api.rs              # HTTP client for CI API endpoints
    ├── auth.rs             # OAuth2 token management
    ├── public_api.rs       # HTTP client for Public API endpoints
    ├── config.rs           # Configuration management (credentials storage)
    ├── output.rs           # Console output utilities (colors, spinners)
    └── commands/
        ├── mod.rs          # Commands module exports
        ├── apikey.rs       # Store CI API key command
        ├── auth.rs         # Store OAuth2 credentials command
        ├── scan.rs         # Differential scan command
        ├── scan_release.rs # Release gating scan command
        ├── upload.rs       # Upload custom results command
        ├── workspace.rs    # Get workspace info command
        ├── users.rs        # List users command
        ├── repos.rs        # List repositories command
        ├── issues.rs       # List/view issues command
        ├── containers.rs   # List containers command
        ├── domains.rs      # Manage domains command
        ├── teams.rs        # List teams command
        ├── compliance.rs   # Compliance status command
        ├── reports.rs      # Reports and activity log command
        └── clouds.rs       # List clouds command
```

## Key Features

### CI API Commands
- `apikey` - Store CI API key
- `scan` - Run differential scans for PR checks
- `scan-release` - Run release gating scans
- `upload` - Upload custom scan results (Checkov, SBOM)

### Public API Commands
- `auth` - Store OAuth2 credentials
- `workspace` - Get workspace info
- `users` - List/view users
- `repos` - List code repositories
- `issues` - List/view issue groups
- `containers` - List/view containers
- `domains` - Create, remove, scan domains
- `teams` - List teams
- `compliance` - SOC2, ISO 27001, NIS2 status
- `reports` - PDF export, CI scans, activity log
- `clouds` - List connected cloud providers

## Authentication

1. **CI API**: Uses `X-AIK-API-SECRET` header with API key
2. **Public API**: Uses OAuth2 Bearer tokens (client credentials flow)

## Region Detection

Based on API key prefix:
- `AIK_CI_US_*` - US region (app.us.aikido.dev)
- `AIK_CI_ME_*` - Middle East region (app.me.aikido.dev)
- Default - EU region (app.aikido.dev)

## Development

### Build

```bash
cargo build --release
```

### Run

```bash
./target/release/aikido-api-client --help
```

### Test

```bash
cargo test
```

### Run Examples

```bash
cargo run --example ci_pipeline -- <repo_id> <base> <head>
cargo run --example public_api_client
```

## Dependencies

- **clap**: Command-line argument parsing with derive macros
- **tokio**: Async runtime
- **reqwest**: HTTP client (with rustls-tls)
- **serde/serde_json**: JSON serialization
- **colored**: Terminal colors
- **indicatif**: Progress spinners
- **dirs**: Platform-specific config directories
- **toml**: Configuration file parsing
- **anyhow/thiserror**: Error handling

## Architecture Decisions

1. **rustls-tls over OpenSSL**: Uses rustls for TLS to avoid OpenSSL system dependency issues
2. **Async/await**: All API operations are async using tokio runtime
3. **Modular commands**: Each command is isolated in its own module
4. **Dual authentication**: Supports both CI API key and OAuth2 credentials
5. **Type-safe API**: Strong typing for all API request/response structures

## Configuration Storage

Credentials stored in `~/.config/aikido-api-client/config.toml`:
- `auth.api_key` - CI API key
- `auth.client_id` - OAuth2 client ID
- `auth.client_secret` - OAuth2 client secret

## Exit Codes

- `0` - Success
- `1` - Error (invalid arguments, API failure, etc.)
- `10` - Scan completed but gate failed (issues found)

## Recent Changes

- December 2025: Initial Rust implementation
- Added OAuth2 authentication for Public API
- Added 10+ Public API commands (workspace, repos, issues, etc.)
- Created examples folder with 5 implementation examples
- Comprehensive README and examples documentation
