//! # Aikido API Client Library
//!
//! This library provides a Rust implementation of the Aikido Security API client.
//! It supports both the CI API (for pipeline integrations) and the Public API
//! (for full workspace management).
//!
//! ## Features
//!
//! ### CI API (X-AIK-API-SECRET authentication)
//! - **Scan Command**: Run differential scans comparing base and head commits for pull request checks
//! - **Scan-Release Command**: Run release gating scans to block releases with open security issues
//! - **Upload Command**: Upload custom scan results (Checkov, JSON SBOM) to Aikido
//!
//! ### Public API (OAuth2 Bearer token authentication)
//! - **Workspace**: Get workspace information
//! - **Users**: List and manage users
//! - **Issues**: Export issues, list issue groups
//! - **Repositories**: List code repositories, export SBOM
//! - **Containers**: List and manage containers
//! - **Domains**: Create, remove, and scan domains/APIs
//! - **Teams**: List and manage teams
//! - **Reports**: Export PDF reports, list CI scans, activity log
//! - **Compliance**: SOC2, NIS2, ISO 27001 compliance status
//! - **Clouds**: List connected cloud providers
//! - **Virtual Machines**: List VMs
//!
//! ## Architecture
//!
//! The library is organized into the following modules:
//!
//! - [`api`]: HTTP client for CI API endpoints
//! - [`public_api`]: HTTP client for Public API endpoints
//! - [`auth`]: OAuth2 token management
//! - [`config`]: Configuration management for credentials
//! - [`output`]: Console output utilities with colors, spinners, and formatting
//! - [`commands`]: CLI command implementations
//!
//! ## Usage
//!
//! ### CI API Usage
//!
//! ```rust,ignore
//! use aikido_api_client::api::AikidoClient;
//!
//! let client = AikidoClient::new("AIK_CI_...");
//! let result = client.start_scan(options).await?;
//! ```
//!
//! ### Public API Usage
//!
//! ```rust,ignore
//! use aikido_api_client::public_api::PublicApiClient;
//!
//! let mut client = PublicApiClient::new("client_id", "client_secret");
//! let workspace = client.get_workspace_info().await?;
//! ```

pub mod api;
pub mod auth;
pub mod commands;
pub mod config;
pub mod output;
pub mod public_api;

pub use api::AikidoClient;
pub use auth::TokenManager;
pub use config::Config;
pub use public_api::PublicApiClient;
