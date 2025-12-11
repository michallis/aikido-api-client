//! # Compliance Check Example
//!
//! This example demonstrates how to check compliance status using the
//! Aikido Public API for SOC2, ISO 27001, and NIS2 frameworks.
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
//! cargo run --example compliance_check
//! ```

use aikido_api_client::public_api::{ComplianceOverview, PublicApiClient};
use std::env;

#[tokio::main]
async fn main() {
    let client_id = env::var("AIKIDO_CLIENT_ID")
        .expect("AIKIDO_CLIENT_ID environment variable not set");
    let client_secret = env::var("AIKIDO_CLIENT_SECRET")
        .expect("AIKIDO_CLIENT_SECRET environment variable not set");

    let mut client = PublicApiClient::new(&client_id, &client_secret);

    println!("=== Aikido Compliance Status ===\n");

    println!("Fetching compliance data...\n");

    let soc2 = client.get_soc2_compliance().await.ok();
    let iso = client.get_iso27001_compliance().await.ok();
    let nis2 = client.get_nis2_compliance().await.ok();

    println!("{:-<50}", "");
    println!("{:<15} {:>10} {:>15}", "FRAMEWORK", "SCORE", "CONTROLS");
    println!("{:-<50}", "");

    if let Some(c) = soc2 {
        print_row("SOC2", &c);
    }
    if let Some(c) = iso {
        print_row("ISO 27001", &c);
    }
    if let Some(c) = nis2 {
        print_row("NIS2", &c);
    }

    println!("{:-<50}", "");
    println!("\nView full compliance details at https://app.aikido.dev/compliance");
}

fn print_row(name: &str, c: &ComplianceOverview) {
    let score = c.score.map(|s| format!("{:.1}%", s)).unwrap_or_else(|| "-".to_string());
    let controls = match (c.controls_passed, c.controls_total) {
        (Some(passed), Some(total)) => format!("{}/{}", passed, total),
        _ => "-".to_string(),
    };

    println!("{:<15} {:>10} {:>15}", name, score, controls);
}
