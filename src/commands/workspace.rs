//! # Workspace Command
//!
//! Get workspace information from the Aikido Public API.

use anyhow::Result;
use colored::Colorize;

use crate::config::Config;
use crate::output;
use crate::public_api::PublicApiClient;

pub async fn execute() -> Result<i32> {
    let config = Config::load()?;
    let (client_id, client_secret) = config.oauth_credentials()?;

    let mut client = PublicApiClient::new(client_id, client_secret);

    let spinner = output::spinner("Fetching workspace information");

    match client.get_workspace_info().await {
        Ok(info) => {
            output::spinner_success(&spinner, "Workspace info retrieved");

            println!("\n{}", "Workspace Information".cyan().bold());
            println!("{:<15} {}", "ID:".bold(), info.id);
            println!("{:<15} {}", "Name:".bold(), info.name);
            if let Some(plan) = info.plan {
                println!("{:<15} {}", "Plan:".bold(), plan);
            }

            Ok(0)
        }
        Err(e) => {
            output::spinner_fail(&spinner, "Failed to fetch workspace info");
            Err(e)
        }
    }
}
