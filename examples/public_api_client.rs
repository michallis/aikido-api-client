//! # Public API Client Example
//!
//! This example demonstrates how to use the Aikido Public API to manage
//! your workspace, view issues, and access various features.
//!
//! ## Prerequisites
//!
//! 1. Get your OAuth2 credentials from https://app.aikido.dev/settings/integrations/api/aikido/rest
//! 2. Set the following environment variables:
//!    - `AIKIDO_CLIENT_ID`
//!    - `AIKIDO_CLIENT_SECRET`
//!
//! ## Usage
//!
//! ```bash
//! cargo run --example public_api_client
//! ```

use aikido_api_client::public_api::{ListCodeReposOptions, PublicApiClient};
use std::env;

#[tokio::main]
async fn main() {
    let client_id = env::var("AIKIDO_CLIENT_ID")
        .expect("AIKIDO_CLIENT_ID environment variable not set");
    let client_secret = env::var("AIKIDO_CLIENT_SECRET")
        .expect("AIKIDO_CLIENT_SECRET environment variable not set");

    let mut client = PublicApiClient::new(&client_id, &client_secret);

    println!("=== Aikido Public API Client Example ===\n");

    println!("1. Getting workspace info...");
    match client.get_workspace_info().await {
        Ok(info) => {
            println!("   Workspace ID: {}", info.id);
            println!("   Name: {}", info.name);
            if let Some(plan) = info.plan {
                println!("   Plan: {}", plan);
            }
        }
        Err(e) => eprintln!("   Error: {}", e),
    }

    println!("\n2. Listing code repositories...");
    let options = ListCodeReposOptions {
        page: Some(0),
        per_page: Some(5),
        ..Default::default()
    };
    match client.list_code_repositories(options).await {
        Ok(repos) => {
            println!("   Found {} repositories:", repos.len());
            for repo in repos.iter().take(5) {
                println!("   - [{}] {} ({})", repo.id, repo.name, repo.provider);
            }
        }
        Err(e) => eprintln!("   Error: {}", e),
    }

    println!("\n3. Listing open issue groups...");
    match client.list_open_issue_groups(Some(0), Some(5)).await {
        Ok(groups) => {
            println!("   Found {} issue groups:", groups.len());
            for group in groups.iter().take(5) {
                let title = group.title.as_deref().unwrap_or("Untitled");
                let severity = group.severity.as_deref().unwrap_or("unknown");
                println!("   - [{}] {} ({})", group.id, title, severity);
            }
        }
        Err(e) => eprintln!("   Error: {}", e),
    }

    println!("\n4. Listing teams...");
    match client.list_teams(Some(0), Some(5)).await {
        Ok(teams) => {
            println!("   Found {} teams:", teams.len());
            for team in teams {
                let members = team.member_count.unwrap_or(0);
                println!("   - [{}] {} ({} members)", team.id, team.name, members);
            }
        }
        Err(e) => eprintln!("   Error: {}", e),
    }

    println!("\n5. Getting compliance status...");
    match client.get_soc2_compliance().await {
        Ok(c) => {
            if let Some(score) = c.score {
                println!("   SOC2 Score: {:.1}%", score);
            }
            if let (Some(passed), Some(total)) = (c.controls_passed, c.controls_total) {
                println!("   Controls: {}/{}", passed, total);
            }
        }
        Err(e) => eprintln!("   Error: {}", e),
    }

    println!("\nDone!");
}
