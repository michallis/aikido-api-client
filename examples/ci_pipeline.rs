//! # CI Pipeline Integration Example
//!
//! This example demonstrates how to integrate Aikido security scans into
//! a CI/CD pipeline using the CI API.
//!
//! ## Prerequisites
//!
//! 1. Get your CI API key from https://app.aikido.dev/settings/integrations/continuous-integration
//! 2. Set the `AIKIDO_API_KEY` environment variable
//!
//! ## Usage
//!
//! ```bash
//! cargo run --example ci_pipeline -- <repository_id> <base_commit> <head_commit>
//! ```

use aikido_api_client::api::{AikidoClient, ScanOptions};
use std::env;
use std::time::Duration;
use tokio::time::sleep;

const EXIT_SUCCESS: i32 = 0;
const EXIT_ERROR: i32 = 1;
const EXIT_GATE_FAILED: i32 = 10;

#[tokio::main]
async fn main() {
    let args: Vec<String> = env::args().collect();

    if args.len() < 4 {
        eprintln!("Usage: {} <repository_id> <base_commit> <head_commit>", args[0]);
        std::process::exit(EXIT_ERROR);
    }

    let repository_id = &args[1];
    let base_commit = &args[2];
    let head_commit = &args[3];

    let api_key = env::var("AIKIDO_API_KEY").expect("AIKIDO_API_KEY environment variable not set");

    println!("Starting Aikido security scan...");
    println!("  Repository: {}", repository_id);
    println!("  Base commit: {}", base_commit);
    println!("  Head commit: {}", head_commit);

    let exit_code = run_scan(&api_key, repository_id, base_commit, head_commit).await;
    std::process::exit(exit_code);
}

async fn run_scan(api_key: &str, repository_id: &str, base_commit: &str, head_commit: &str) -> i32 {
    let client = AikidoClient::new(api_key);

    let options = ScanOptions {
        repository_id: repository_id.to_string(),
        base_commit_id: Some(base_commit.to_string()),
        head_commit_id: Some(head_commit.to_string()),
        branch_name: None,
        pull_request_metadata: None,
        self_managed_scanners: None,
        fail_on_dependency_scan: Some(true),
        fail_on_sast_scan: Some(false),
        fail_on_iac_scan: Some(false),
        fail_on_secrets_scan: Some(false),
        minimum_severity: Some("HIGH".to_string()),
        version: "1.0.0".to_string(),
        is_release_gating: Some(false),
        base_branch: None,
    };

    let start_result = match client.start_scan(options).await {
        Ok(result) => {
            println!("Scan started with ID: {}", result.scan_id);
            result
        }
        Err(e) => {
            eprintln!("Failed to start scan: {}", e);
            return EXIT_ERROR;
        }
    };

    println!("Waiting for scan to complete...");
    let poll_interval = Duration::from_secs(5);

    loop {
        sleep(poll_interval).await;

        match client.poll_scan_status(start_result.scan_id).await {
            Ok(result) => {
                if result.all_scans_completed {
                    let gate_passed = result.gate_passed.unwrap_or(true);

                    if gate_passed {
                        println!("Scan completed successfully - no issues found!");
                        if let Some(url) = result.diff_url {
                            println!("View results: {}", url);
                        }
                        return EXIT_SUCCESS;
                    } else {
                        println!("Scan completed - security issues found!");
                        if let Some(count) = result.new_issues_found {
                            println!("New issues: {}", count);
                        }
                        if let Some(url) = result.diff_url {
                            println!("View results: {}", url);
                        }
                        return EXIT_GATE_FAILED;
                    }
                }
                print!(".");
            }
            Err(e) => {
                eprintln!("\nFailed to poll scan status: {}", e);
                return EXIT_ERROR;
            }
        }
    }
}
