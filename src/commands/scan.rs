//! # Scan Command
//!
//! The scan command runs differential security scans comparing a base commit
//! with a head commit. This is primarily used for pull request checks to
//! identify new security issues introduced in a feature branch.
//!
//! ## Usage
//!
//! ```bash
//! aikido-api-client scan <repository_id> <base_commit> <head_commit> [branch_name]
//! ```
//!
//! ## Arguments
//!
//! - `repository_id` - Your Git provider's repository ID (GitHub, GitLab, etc.)
//! - `base_commit` - The base commit SHA (40 characters) to compare from
//! - `head_commit` - The head commit SHA (40 characters) to compare to
//! - `branch_name` - Optional branch name (default: "main")
//!
//! ## Options
//!
//! - `--pull-request-title <title>` - PR title for context
//! - `--pull-request-url <url>` - PR URL for linking
//! - `--no-fail-on-dependency-scan` - Don't fail on new CVEs
//! - `--fail-on-sast-scan` - Fail on new SAST issues
//! - `--fail-on-iac-scan` - Fail on new IaC issues
//! - `--fail-on-secrets-scan` - Fail on exposed secrets
//! - `--minimum-severity-level <level>` - Filter by severity (LOW, MEDIUM, HIGH, CRITICAL)
//! - `--poll-interval <seconds>` - Polling interval (default: 5)
//!
//! ## Exit Codes
//!
//! - `0` - Scan passed (no blocking issues)
//! - `1` - Error occurred
//! - `10` - Scan completed but gate failed (issues found)
//!
//! ## Example
//!
//! ```bash
//! # Basic scan
//! aikido-api-client scan 12345 abc123... def456... feature-branch
//!
//! # With options
//! aikido-api-client scan 12345 abc123... def456... \
//!     --fail-on-sast-scan \
//!     --minimum-severity-level HIGH
//! ```

use anyhow::Result;
use clap::Args;
use std::time::Duration;
use tokio::time::sleep;

use crate::api::{AikidoClient, PullRequestMetadata, ScanOptions};
use crate::config;
use crate::output;

/// Command-line arguments for the scan command
#[derive(Args, Debug)]
pub struct ScanArgs {
    /// Repository ID from your Git provider (GitHub, GitLab, Bitbucket, etc.)
    #[arg(value_name = "REPOSITORY_ID")]
    pub repository_id: String,

    /// Base commit SHA (40 hex characters) - the commit to compare from
    #[arg(value_name = "BASE_COMMIT", value_parser = validate_commit_id)]
    pub base_commit_id: String,

    /// Head commit SHA (40 hex characters) - the commit to compare to
    #[arg(value_name = "HEAD_COMMIT", value_parser = validate_commit_id)]
    pub head_commit_id: String,

    /// Branch name (default: "main")
    #[arg(value_name = "BRANCH_NAME", default_value = "main")]
    pub branch_name: String,

    /// Pull request title for context
    #[arg(long = "pull-request-title", value_name = "TITLE")]
    pub pull_request_title: Option<String>,

    /// Pull request URL for linking
    #[arg(long = "pull-request-url", value_name = "URL")]
    pub pull_request_url: Option<String>,

    /// Self-managed scanners to use (checkov, json-sbom)
    #[arg(long = "self-managed-scanners", value_name = "SCANNERS", num_args = 1..)]
    pub self_managed_scanners: Option<Vec<String>>,

    /// Don't fail on new dependency vulnerabilities
    #[arg(long = "no-fail-on-dependency-scan")]
    pub no_fail_on_dependency_scan: bool,

    /// Fail when new SAST issues are detected
    #[arg(long = "fail-on-sast-scan")]
    pub fail_on_sast_scan: bool,

    /// Fail when new IaC issues are detected
    #[arg(long = "fail-on-iac-scan")]
    pub fail_on_iac_scan: bool,

    /// Fail when new exposed secrets are detected
    #[arg(long = "fail-on-secrets-scan")]
    pub fail_on_secrets_scan: bool,

    /// Minimum severity level (LOW, MEDIUM, HIGH, CRITICAL)
    #[arg(long = "minimum-severity-level", value_name = "LEVEL")]
    pub minimum_severity_level: Option<String>,

    /// Polling interval in seconds (default: 5)
    #[arg(long = "poll-interval", value_name = "SECONDS", default_value = "5")]
    pub poll_interval: u64,

    /// Base branch for the scan
    #[arg(long = "base-branch", value_name = "BRANCH")]
    pub base_branch: Option<String>,
}

/// Validate that a commit ID is a valid 40-character hex string
///
/// Git commit SHAs are 40 hexadecimal characters. This function validates
/// the format before making API calls.
///
/// # Arguments
///
/// * `s` - The string to validate
///
/// # Returns
///
/// The validated commit ID, or an error if invalid.
fn validate_commit_id(s: &str) -> Result<String, String> {
    if s.len() != 40 {
        return Err(format!(
            "Commit ID must be exactly 40 characters (got {})",
            s.len()
        ));
    }

    if !s.chars().all(|c| c.is_ascii_hexdigit()) {
        return Err("Commit ID must contain only hexadecimal characters (0-9, a-f)".to_string());
    }

    Ok(s.to_lowercase())
}

/// Execute the scan command
///
/// Starts a differential scan and polls until completion.
///
/// # Arguments
///
/// * `args` - The parsed command-line arguments
/// * `cli_key` - Optional API key from command line
///
/// # Returns
///
/// Exit code: 0 for success, 1 for error, 10 for failed gate.
pub async fn execute(args: ScanArgs, cli_key: Option<&str>) -> Result<i32> {
    // Get API key
    let api_key = config::get_api_key(cli_key)?;
    let client = AikidoClient::new(&api_key);

    // Build scan options
    let options = build_scan_options(&args);

    // Start the scan
    let spinner = output::spinner("Starting Aikido Security scan");

    let start_result = match client.start_scan(options).await {
        Ok(result) => {
            output::spinner_success(&spinner, &format!("Scan started (ID: {})", result.scan_id));
            result
        }
        Err(e) => {
            output::spinner_fail(&spinner, "Failed to start scan");
            return Err(e);
        }
    };

    // Poll for completion
    let poll_spinner = output::spinner("Waiting for scan to complete");
    let mut poll_count = 1;

    loop {
        // Wait before polling
        sleep(Duration::from_secs(args.poll_interval)).await;

        poll_spinner.set_message(format!("Polling for scan results ({})", poll_count));
        poll_count += 1;

        match client.poll_scan_status(start_result.scan_id).await {
            Ok(result) => {
                if result.all_scans_completed {
                    // Scan completed - check results
                    let gate_passed = result.gate_passed.unwrap_or(true);

                    if gate_passed {
                        output::spinner_success(&poll_spinner, "Scan completed, no new issues found");
                        output::print_scan_results(
                            None,
                            None,
                            result.diff_url.as_deref(),
                        );
                        return Ok(0);
                    } else {
                        output::spinner_fail(&poll_spinner, "Scan completed with issues");
                        output::print_scan_results(
                            result.new_issues_found,
                            result.issue_links.as_deref(),
                            result.diff_url.as_deref(),
                        );
                        return Ok(10);
                    }
                }
                // Continue polling
            }
            Err(e) => {
                output::spinner_fail(&poll_spinner, "Failed to poll scan status");
                return Err(e);
            }
        }
    }
}

/// Build ScanOptions from command-line arguments
///
/// Converts the CLI arguments into the API request structure.
///
/// # Arguments
///
/// * `args` - The parsed command-line arguments
///
/// # Returns
///
/// A `ScanOptions` struct ready for the API call.
fn build_scan_options(args: &ScanArgs) -> ScanOptions {
    // Build pull request metadata if provided
    let pull_request_metadata = if args.pull_request_title.is_some() || args.pull_request_url.is_some() {
        Some(PullRequestMetadata {
            title: args.pull_request_title.clone(),
            url: args.pull_request_url.clone(),
        })
    } else {
        None
    };

    ScanOptions {
        repository_id: args.repository_id.clone(),
        base_commit_id: Some(args.base_commit_id.clone()),
        head_commit_id: Some(args.head_commit_id.clone()),
        branch_name: Some(args.branch_name.clone()),
        pull_request_metadata,
        self_managed_scanners: args.self_managed_scanners.clone(),
        fail_on_dependency_scan: if args.no_fail_on_dependency_scan {
            Some(false)
        } else {
            None
        },
        fail_on_sast_scan: if args.fail_on_sast_scan {
            Some(true)
        } else {
            None
        },
        fail_on_iac_scan: if args.fail_on_iac_scan {
            Some(true)
        } else {
            None
        },
        fail_on_secrets_scan: if args.fail_on_secrets_scan {
            Some(true)
        } else {
            None
        },
        minimum_severity: args.minimum_severity_level.clone(),
        version: "1.0.0".to_string(),
        is_release_gating: Some(false),
        base_branch: args.base_branch.clone(),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_validate_commit_id_valid() {
        let valid = "a".repeat(40);
        assert!(validate_commit_id(&valid).is_ok());

        let hex_valid = "0123456789abcdef0123456789abcdef01234567";
        assert!(validate_commit_id(hex_valid).is_ok());
    }

    #[test]
    fn test_validate_commit_id_invalid_length() {
        let short = "a".repeat(39);
        assert!(validate_commit_id(&short).is_err());

        let long = "a".repeat(41);
        assert!(validate_commit_id(&long).is_err());
    }

    #[test]
    fn test_validate_commit_id_invalid_chars() {
        let invalid = "g".repeat(40); // 'g' is not a hex character
        assert!(validate_commit_id(&invalid).is_err());
    }
}
