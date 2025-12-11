//! # Scan-Release Command
//!
//! The scan-release command runs release gating scans to check for open
//! security issues before a deployment or release.
//!
//! ## Usage
//!
//! ```bash
//! aikido-api-client scan-release <repository_id> <commit_id>
//! ```
//!
//! ## Arguments
//!
//! - `repository_id` - Your Git provider's repository ID
//! - `commit_id` - The commit SHA (40 characters) to scan
//!
//! ## Options
//!
//! - `--no-fail-on-dependency-scan` - Don't fail on CVEs
//! - `--fail-on-sast-scan` - Fail on SAST issues
//! - `--fail-on-iac-scan` - Fail on IaC issues
//! - `--fail-on-secrets-scan` - Fail on exposed secrets
//! - `--minimum-severity-level <level>` - Filter by severity
//! - `--poll-interval <seconds>` - Polling interval (default: 10)
//!
//! ## Use Case
//!
//! Use this command to block releases or deployments when security issues
//! are present. Unlike the `scan` command which compares commits, this
//! checks the overall security status of a specific commit.
//!
//! ## Exit Codes
//!
//! - `0` - Gate passed (no blocking issues)
//! - `1` - Error occurred
//! - `10` - Gate failed (issues found)
//!
//! ## Example
//!
//! ```bash
//! # Basic release scan
//! aikido-api-client scan-release my-repo abc123...
//!
//! # Block on high severity issues only
//! aikido-api-client scan-release my-repo abc123... \
//!     --minimum-severity-level HIGH
//! ```

use anyhow::Result;
use clap::Args;
use std::time::Duration;
use tokio::time::sleep;

use crate::api::{AikidoClient, ScanOptions};
use crate::config;
use crate::output;

/// Command-line arguments for the scan-release command
#[derive(Args, Debug)]
pub struct ScanReleaseArgs {
    /// Repository ID or name from your Git provider
    #[arg(value_name = "REPOSITORY_ID")]
    pub repository_id: String,

    /// Commit SHA (40 hex characters) to scan
    #[arg(value_name = "COMMIT_ID", value_parser = validate_commit_id)]
    pub commit_id: String,

    /// Don't fail on dependency vulnerabilities
    #[arg(long = "no-fail-on-dependency-scan")]
    pub no_fail_on_dependency_scan: bool,

    /// Fail when SAST issues are present
    #[arg(long = "fail-on-sast-scan")]
    pub fail_on_sast_scan: bool,

    /// Fail when IaC issues are present
    #[arg(long = "fail-on-iac-scan")]
    pub fail_on_iac_scan: bool,

    /// Fail when exposed secrets are present
    #[arg(long = "fail-on-secrets-scan")]
    pub fail_on_secrets_scan: bool,

    /// Minimum severity level (LOW, MEDIUM, HIGH, CRITICAL)
    #[arg(long = "minimum-severity-level", value_name = "LEVEL")]
    pub minimum_severity_level: Option<String>,

    /// Polling interval in seconds (default: 10)
    #[arg(long = "poll-interval", value_name = "SECONDS", default_value = "10")]
    pub poll_interval: u64,
}

/// Validate that a commit ID is a valid 40-character hex string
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

/// Execute the scan-release command
///
/// Starts a release gating scan and polls until completion.
///
/// # Arguments
///
/// * `args` - The parsed command-line arguments
/// * `cli_key` - Optional API key from command line
///
/// # Returns
///
/// Exit code: 0 for success, 1 for error, 10 for failed gate.
pub async fn execute(args: ScanReleaseArgs, cli_key: Option<&str>) -> Result<i32> {
    // Get API key
    let api_key = config::get_api_key(cli_key)?;
    let client = AikidoClient::new(&api_key);

    // Build scan options for release gating
    let options = build_release_scan_options(&args);

    // Start the scan
    let spinner = output::spinner("Starting release gating scan");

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
    let poll_spinner = output::spinner("Waiting for release scan to complete");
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
                        output::spinner_success(&poll_spinner, "Release gate passed - no blocking issues");
                        output::print_scan_results(
                            None,
                            None,
                            result.diff_url.as_deref(),
                        );
                        return Ok(0);
                    } else {
                        output::spinner_fail(&poll_spinner, "Release gate failed - issues found");
                        output::print_scan_results(
                            result.open_issues_found,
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

/// Build ScanOptions for release gating
///
/// Creates the API request structure for a release scan.
///
/// # Arguments
///
/// * `args` - The parsed command-line arguments
///
/// # Returns
///
/// A `ScanOptions` struct configured for release gating.
fn build_release_scan_options(args: &ScanReleaseArgs) -> ScanOptions {
    ScanOptions {
        repository_id: args.repository_id.clone(),
        base_commit_id: None, // Not used for release scans
        head_commit_id: Some(args.commit_id.clone()),
        branch_name: None,
        pull_request_metadata: None,
        self_managed_scanners: None,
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
        is_release_gating: Some(true),
        base_branch: None,
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_validate_commit_id() {
        let valid = "0123456789abcdef0123456789abcdef01234567";
        assert!(validate_commit_id(valid).is_ok());

        let invalid = "invalid";
        assert!(validate_commit_id(invalid).is_err());
    }
}
