//! # Aikido API Client Module
//!
//! This module provides the HTTP client for communicating with the Aikido Security API.
//! It handles authentication, request building, and response parsing for all API endpoints.
//!
//! ## API Endpoints
//!
//! The Aikido CI API provides the following endpoints:
//!
//! - `POST /api/integrations/continuous_integration/scan/repository` - Start a new scan
//! - `GET /api/integrations/continuous_integration/scan/repository` - Poll scan status
//! - `POST /api/integrations/continuous_integration/scan/custom` - Upload custom scan results
//!
//! ## Region Support
//!
//! The client automatically selects the correct API endpoint based on the API key prefix:
//!
//! - `AIK_CI_US_*` - US region (app.us.aikido.dev)
//! - `AIK_CI_ME_*` - Middle East region (app.me.aikido.dev)
//! - Default - EU region (app.aikido.dev)
//!
//! ## Example
//!
//! ```rust,ignore
//! use aikido_api_client::api::{AikidoClient, ScanOptions};
//!
//! let client = AikidoClient::new("your-api-key");
//! let result = client.start_scan(ScanOptions {
//!     repository_id: "12345".to_string(),
//!     base_commit_id: "abc123...".to_string(),
//!     head_commit_id: "def456...".to_string(),
//!     ..Default::default()
//! }).await?;
//! ```

use anyhow::{Context, Result};
use serde::{Deserialize, Serialize};
use thiserror::Error;

use crate::output;

/// Custom error types for API operations
#[derive(Error, Debug)]
pub enum ApiError {
    /// HTTP request failed
    #[error("HTTP request failed: {0}")]
    RequestFailed(#[from] reqwest::Error),

    /// API returned an error response
    #[error("API error (status {status}): {message}")]
    ApiResponse { status: u16, message: String },

    /// Invalid API key format
    #[error("Invalid API key format")]
    InvalidApiKey,

    /// Repository not found
    #[error("Repository not found. Please verify your repository ID and commit IDs.")]
    NotFound,
}

/// HTTP client for the Aikido Security API
///
/// Handles all communication with the Aikido API including authentication,
/// request construction, and response parsing.
///
/// # Example
///
/// ```rust,ignore
/// let client = AikidoClient::new("AIK_CI_...");
/// let scan_result = client.start_scan(options).await?;
/// ```
pub struct AikidoClient {
    /// The HTTP client instance
    client: reqwest::Client,
    /// API key for authentication
    api_key: String,
    /// Base URL for API requests (region-specific)
    base_url: String,
}

impl AikidoClient {
    /// Create a new API client with the given API key
    ///
    /// The base URL is automatically determined based on the API key prefix:
    /// - `AIK_CI_US_*` -> US region
    /// - `AIK_CI_ME_*` -> Middle East region
    /// - Default -> EU region
    ///
    /// # Arguments
    ///
    /// * `api_key` - Your Aikido CI API key
    ///
    /// # Example
    ///
    /// ```rust,ignore
    /// let client = AikidoClient::new("AIK_CI_EU_abc123");
    /// ```
    pub fn new(api_key: &str) -> Self {
        let base_url = Self::get_api_url(api_key);
        output::debug(&format!("Using API URL: {}", base_url));

        Self {
            client: reqwest::Client::new(),
            api_key: api_key.to_string(),
            base_url,
        }
    }

    /// Determine the API URL based on the API key prefix
    ///
    /// Aikido operates in multiple regions. The API key prefix indicates
    /// which region the key belongs to:
    ///
    /// - `AIK_CI_US_` - United States
    /// - `AIK_CI_ME_` - Middle East
    /// - Default - European Union
    fn get_api_url(api_key: &str) -> String {
        if api_key.starts_with("AIK_CI_US_") {
            std::env::var("AIKIDO_US_API").unwrap_or_else(|_| "https://app.us.aikido.dev".to_string())
        } else if api_key.starts_with("AIK_CI_ME_") {
            std::env::var("AIKIDO_ME_API").unwrap_or_else(|_| "https://app.me.aikido.dev".to_string())
        } else {
            std::env::var("AIKIDO_API").unwrap_or_else(|_| "https://app.aikido.dev".to_string())
        }
    }

    /// Start a new security scan
    ///
    /// Initiates a scan for the specified repository comparing the base and head commits.
    /// Returns a scan ID that can be used to poll for results.
    ///
    /// # Arguments
    ///
    /// * `options` - Scan configuration options
    ///
    /// # Returns
    ///
    /// Returns `StartScanResult` containing the scan ID on success.
    ///
    /// # Errors
    ///
    /// - `ApiError::NotFound` - Repository or commits not found
    /// - `ApiError::RequestFailed` - Network or HTTP error
    pub async fn start_scan(&self, options: ScanOptions) -> Result<StartScanResult> {
        let url = format!("{}/api/integrations/continuous_integration/scan/repository", self.base_url);
        
        output::debug(&format!("Starting scan with options: {:?}", options));
        
        let response = self.client
            .post(&url)
            .header("Content-Type", "application/json")
            .header("X-AIK-API-SECRET", &self.api_key)
            .json(&options)
            .send()
            .await
            .context("Failed to send scan request")?;

        let status = response.status();
        
        if status == reqwest::StatusCode::NOT_FOUND {
            return Err(ApiError::NotFound.into());
        }

        if !status.is_success() {
            let error_text = response.text().await.unwrap_or_else(|_| "Unknown error".to_string());
            return Err(ApiError::ApiResponse {
                status: status.as_u16(),
                message: error_text,
            }.into());
        }

        let result: StartScanResult = response.json().await
            .context("Failed to parse scan response")?;
        
        output::debug(&format!("Scan started with ID: {}", result.scan_id));
        
        Ok(result)
    }

    /// Poll the status of an ongoing scan
    ///
    /// Checks the current status of a scan, including completion status for
    /// each scan type (dependency, SAST, IaC, secrets).
    ///
    /// # Arguments
    ///
    /// * `scan_id` - The scan ID returned from `start_scan`
    ///
    /// # Returns
    ///
    /// Returns `PollScanResult` with current scan status and results if completed.
    pub async fn poll_scan_status(&self, scan_id: i64) -> Result<PollScanResult> {
        let url = format!("{}/api/integrations/continuous_integration/scan/repository", self.base_url);
        
        output::debug(&format!("Polling scan status for ID: {}", scan_id));
        
        let response = self.client
            .get(&url)
            .header("Content-Type", "application/json")
            .header("X-AIK-API-SECRET", &self.api_key)
            .query(&[("scan_id", scan_id.to_string())])
            .send()
            .await
            .context("Failed to poll scan status")?;

        let status = response.status();
        
        if !status.is_success() {
            let error_text = response.text().await.unwrap_or_else(|_| "Unknown error".to_string());
            return Err(ApiError::ApiResponse {
                status: status.as_u16(),
                message: error_text,
            }.into());
        }

        let result: PollScanResult = response.json().await
            .context("Failed to parse poll response")?;
        
        output::debug(&format!("Poll result: {:?}", result));
        
        Ok(result)
    }

    /// Upload custom scan results
    ///
    /// Uploads results from external security scanners like Checkov or JSON SBOM files.
    ///
    /// # Arguments
    ///
    /// * `options` - Upload options including payload type and content
    ///
    /// # Returns
    ///
    /// Returns `UploadResult` indicating success or failure.
    pub async fn upload_custom_result(&self, options: UploadOptions) -> Result<UploadResult> {
        let url = format!("{}/api/integrations/continuous_integration/scan/custom", self.base_url);
        
        output::debug(&format!("Uploading custom result: {:?}", options));
        
        let response = self.client
            .post(&url)
            .header("Content-Type", "application/json")
            .header("X-AIK-API-SECRET", &self.api_key)
            .json(&options)
            .send()
            .await
            .context("Failed to upload custom result")?;

        let status = response.status();
        
        if !status.is_success() {
            let error_text = response.text().await.unwrap_or_else(|_| "Unknown error".to_string());
            return Err(ApiError::ApiResponse {
                status: status.as_u16(),
                message: error_text,
            }.into());
        }

        let result: UploadResult = response.json().await
            .context("Failed to parse upload response")?;
        
        Ok(result)
    }
}

// ============================================================================
// Request/Response Types
// ============================================================================

/// Options for starting a security scan
///
/// Contains all configuration for a scan request including repository info,
/// commit IDs, and scan behavior settings.
#[derive(Debug, Serialize, Default)]
pub struct ScanOptions {
    /// Repository ID from your Git provider (GitHub, GitLab, Bitbucket, etc.)
    pub repository_id: String,
    
    /// Base commit SHA (40 characters) - the commit to compare from
    #[serde(skip_serializing_if = "Option::is_none")]
    pub base_commit_id: Option<String>,
    
    /// Head commit SHA (40 characters) - the commit to compare to
    #[serde(skip_serializing_if = "Option::is_none")]
    pub head_commit_id: Option<String>,
    
    /// Branch name being scanned
    #[serde(skip_serializing_if = "Option::is_none")]
    pub branch_name: Option<String>,
    
    /// Pull request metadata for enhanced context
    #[serde(skip_serializing_if = "Option::is_none")]
    pub pull_request_metadata: Option<PullRequestMetadata>,
    
    /// List of self-managed scanners to use
    #[serde(skip_serializing_if = "Option::is_none")]
    pub self_managed_scanners: Option<Vec<String>>,
    
    /// Whether to fail on new dependency vulnerabilities (default: true)
    #[serde(skip_serializing_if = "Option::is_none")]
    pub fail_on_dependency_scan: Option<bool>,
    
    /// Whether to fail on new SAST issues (default: false)
    #[serde(skip_serializing_if = "Option::is_none")]
    pub fail_on_sast_scan: Option<bool>,
    
    /// Whether to fail on new IaC issues (default: false)
    #[serde(skip_serializing_if = "Option::is_none")]
    pub fail_on_iac_scan: Option<bool>,
    
    /// Whether to fail on new exposed secrets (default: false)
    #[serde(skip_serializing_if = "Option::is_none")]
    pub fail_on_secrets_scan: Option<bool>,
    
    /// Minimum severity level to report (LOW, MEDIUM, HIGH, CRITICAL)
    #[serde(skip_serializing_if = "Option::is_none")]
    pub minimum_severity: Option<String>,
    
    /// Client version for API compatibility
    pub version: String,
    
    /// Whether this is a release gating scan
    #[serde(skip_serializing_if = "Option::is_none")]
    pub is_release_gating: Option<bool>,
    
    /// Base branch for release gating scans
    #[serde(skip_serializing_if = "Option::is_none")]
    pub base_branch: Option<String>,
}

/// Pull request metadata for enhanced scan context
#[derive(Debug, Serialize, Clone)]
pub struct PullRequestMetadata {
    /// Title of the pull request
    #[serde(skip_serializing_if = "Option::is_none")]
    pub title: Option<String>,
    
    /// URL of the pull request
    #[serde(skip_serializing_if = "Option::is_none")]
    pub url: Option<String>,
}

/// Result from starting a scan
#[derive(Debug, Deserialize)]
pub struct StartScanResult {
    /// Unique identifier for the scan, used for polling
    pub scan_id: i64,
}

/// Result from polling scan status
///
/// Contains completion status for all scan types and results if completed.
#[derive(Debug, Deserialize)]
pub struct PollScanResult {
    /// Whether all scans have completed
    pub all_scans_completed: bool,
    
    /// Whether dependency scan has completed
    #[serde(default)]
    pub dependency_scan_completed: bool,
    
    /// Whether SAST scan has completed
    #[serde(default)]
    pub sast_scan_completed: bool,
    
    /// Whether IaC scan has completed
    #[serde(default)]
    pub iac_scan_completed: bool,
    
    /// Whether secrets scan has completed
    #[serde(default)]
    pub secrets_scan_completed: bool,
    
    /// Whether SBOM scan has completed (optional)
    #[serde(default)]
    pub sbom_scan_completed: Option<bool>,
    
    /// Whether the security gate passed (no blocking issues found)
    #[serde(default)]
    pub gate_passed: Option<bool>,
    
    /// Number of new issues found (feature branch scans)
    #[serde(default)]
    pub new_issues_found: Option<i32>,
    
    /// Number of new dependency issues
    #[serde(default)]
    pub new_dependency_issues_found: Option<i32>,
    
    /// Number of new SAST issues
    #[serde(default)]
    pub new_sast_issues_found: Option<i32>,
    
    /// Number of new IaC issues
    #[serde(default)]
    pub new_iac_issues_found: Option<i32>,
    
    /// Number of new leaked secrets
    #[serde(default)]
    pub new_leaked_secret_issues_found: Option<i32>,
    
    /// URL to view the diff in Aikido
    #[serde(default)]
    pub diff_url: Option<String>,
    
    /// Number of open issues (release scans)
    #[serde(default)]
    pub open_issues_found: Option<i32>,
    
    /// Links to individual issues
    #[serde(default)]
    pub issue_links: Option<Vec<String>>,
}

/// Options for uploading custom scan results
#[derive(Debug, Serialize)]
pub struct UploadOptions {
    /// Scan ID to associate results with (optional)
    #[serde(skip_serializing_if = "Option::is_none")]
    pub scan_id: Option<i64>,
    
    /// Repository ID
    pub repository_id: String,
    
    /// Container image name (optional)
    #[serde(skip_serializing_if = "Option::is_none")]
    pub container_image_name: Option<String>,
    
    /// Type of payload being uploaded
    pub payload_type: PayloadType,
    
    /// The payload content (JSON string)
    pub payload: String,
}

/// Types of custom payloads that can be uploaded
#[derive(Debug, Serialize, Clone, Copy, PartialEq, Eq)]
#[serde(rename_all = "kebab-case")]
pub enum PayloadType {
    /// Checkov infrastructure-as-code scan results
    Checkov,
    /// JSON Software Bill of Materials
    JsonSbom,
}

impl std::str::FromStr for PayloadType {
    type Err = String;

    fn from_str(s: &str) -> Result<Self, Self::Err> {
        match s.to_lowercase().as_str() {
            "checkov" => Ok(PayloadType::Checkov),
            "json-sbom" | "jsonsbom" => Ok(PayloadType::JsonSbom),
            _ => Err(format!("Unknown payload type: {}. Valid options: checkov, json-sbom", s)),
        }
    }
}

/// Result from uploading custom scan results
#[derive(Debug, Deserialize)]
pub struct UploadResult {
    /// Whether the upload was successful (1 = success)
    pub success: i32,
}

/// Minimum severity levels for filtering scan results
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum SeverityLevel {
    Low,
    Medium,
    High,
    Critical,
}

impl std::fmt::Display for SeverityLevel {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            SeverityLevel::Low => write!(f, "LOW"),
            SeverityLevel::Medium => write!(f, "MEDIUM"),
            SeverityLevel::High => write!(f, "HIGH"),
            SeverityLevel::Critical => write!(f, "CRITICAL"),
        }
    }
}

impl std::str::FromStr for SeverityLevel {
    type Err = String;

    fn from_str(s: &str) -> Result<Self, Self::Err> {
        match s.to_uppercase().as_str() {
            "LOW" => Ok(SeverityLevel::Low),
            "MEDIUM" => Ok(SeverityLevel::Medium),
            "HIGH" => Ok(SeverityLevel::High),
            "CRITICAL" => Ok(SeverityLevel::Critical),
            _ => Err(format!("Unknown severity level: {}. Valid options: LOW, MEDIUM, HIGH, CRITICAL", s)),
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_severity_level_parsing() {
        assert_eq!("LOW".parse::<SeverityLevel>().unwrap(), SeverityLevel::Low);
        assert_eq!("medium".parse::<SeverityLevel>().unwrap(), SeverityLevel::Medium);
        assert_eq!("HIGH".parse::<SeverityLevel>().unwrap(), SeverityLevel::High);
        assert_eq!("critical".parse::<SeverityLevel>().unwrap(), SeverityLevel::Critical);
    }

    #[test]
    fn test_payload_type_parsing() {
        assert_eq!("checkov".parse::<PayloadType>().unwrap(), PayloadType::Checkov);
        assert_eq!("json-sbom".parse::<PayloadType>().unwrap(), PayloadType::JsonSbom);
    }

    #[test]
    fn test_api_url_selection() {
        assert!(AikidoClient::get_api_url("AIK_CI_US_test").contains("us"));
        assert!(AikidoClient::get_api_url("AIK_CI_ME_test").contains("me"));
        assert!(AikidoClient::get_api_url("AIK_CI_test").contains("aikido.dev"));
    }
}
