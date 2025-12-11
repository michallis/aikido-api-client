//! # Release Gate Example
//!
//! This example demonstrates how to use Aikido as a release gate to prevent
//! deployments when there are open security issues.
//!
//! ## Prerequisites
//!
//! 1. Get your CI API key from https://app.aikido.dev/settings/integrations/continuous-integration
//! 2. Set the `AIKIDO_API_KEY` environment variable
//!
//! ## Usage
//!
//! ```bash
//! cargo run --example release_gate -- <repository_id> <commit_sha>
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

    if args.len() < 3 {
        eprintln!("Usage: {} <repository_id> <commit_sha>", args[0]);
        std::process::exit(EXIT_ERROR);
    }

    let repository_id = &args[1];
    let commit_sha = &args[2];

    let api_key = env::var("AIKIDO_API_KEY")
        .expect("AIKIDO_API_KEY environment variable not set");

    println!("=== Aikido Release Gate ===");
    println!("Repository: {}", repository_id);
    println!("Commit: {}", commit_sha);
    println!();

    let exit_code = run_release_scan(&api_key, repository_id, commit_sha).await;

    match exit_code {
        EXIT_SUCCESS => println!("\nRELEASE APPROVED - No blocking issues found"),
        EXIT_GATE_FAILED => println!("\nRELEASE BLOCKED - Security issues must be resolved"),
        _ => println!("\nRELEASE CHECK FAILED - Unable to complete security scan"),
    }

    std::process::exit(exit_code);
}

async fn run_release_scan(api_key: &str, repository_id: &str, commit_sha: &str) -> i32 {
    let client = AikidoClient::new(api_key);

    let options = ScanOptions {
        repository_id: repository_id.to_string(),
        base_commit_id: None,
        head_commit_id: Some(commit_sha.to_string()),
        branch_name: Some("main".to_string()),
        pull_request_metadata: None,
        self_managed_scanners: None,
        fail_on_dependency_scan: Some(true),
        fail_on_sast_scan: Some(true),
        fail_on_iac_scan: Some(true),
        fail_on_secrets_scan: Some(true),
        minimum_severity: Some("MEDIUM".to_string()),
        version: "1.0.0".to_string(),
        is_release_gating: Some(true),
        base_branch: Some("main".to_string()),
    };

    println!("Starting release gating scan...");

    let start_result = match client.start_scan(options).await {
        Ok(result) => {
            println!("Scan ID: {}", result.scan_id);
            result
        }
        Err(e) => {
            eprintln!("Failed to start scan: {}", e);
            return EXIT_ERROR;
        }
    };

    println!("Waiting for scan results...");

    loop {
        sleep(Duration::from_secs(10)).await;

        match client.poll_scan_status(start_result.scan_id).await {
            Ok(result) => {
                if result.all_scans_completed {
                    let gate_passed = result.gate_passed.unwrap_or(true);

                    println!("\n--- Scan Results ---");

                    if let Some(count) = result.open_issues_found {
                        println!("Open issues: {}", count);
                    }

                    if let Some(links) = result.issue_links {
                        if !links.is_empty() {
                            println!("\nIssue links:");
                            for link in links.iter().take(5) {
                                println!("  - {}", link);
                            }
                            if links.len() > 5 {
                                println!("  ... and {} more", links.len() - 5);
                            }
                        }
                    }

                    return if gate_passed { EXIT_SUCCESS } else { EXIT_GATE_FAILED };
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
