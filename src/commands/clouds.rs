//! # Clouds Command
//!
//! List connected cloud providers from the Aikido Public API.

use anyhow::Result;
use colored::Colorize;

use crate::config::Config;
use crate::output;
use crate::public_api::PublicApiClient;

pub async fn execute() -> Result<i32> {
    let config = Config::load()?;
    let (client_id, client_secret) = config.oauth_credentials()?;

    let mut client = PublicApiClient::new(client_id, client_secret);

    let spinner = output::spinner("Fetching connected clouds");

    match client.list_clouds().await {
        Ok(clouds) => {
            output::spinner_success(&spinner, &format!("Found {} clouds", clouds.len()));

            if clouds.is_empty() {
                println!("\n{}", "No connected clouds found.".yellow());
            } else {
                println!("\n{}", "Connected Clouds".cyan().bold());
                println!("{}", "-".repeat(60));

                for cloud in clouds {
                    let status_color = match cloud.status.as_deref() {
                        Some("connected") => "connected".green(),
                        Some("error") => "error".red(),
                        Some(s) => s.to_string().yellow(),
                        None => "unknown".dimmed(),
                    };

                    println!(
                        "{:<8} {:<20} {:<15} {}",
                        format!("[{}]", cloud.id).dimmed(),
                        cloud.name.unwrap_or_default().bold(),
                        cloud.provider.unwrap_or_default().cyan(),
                        status_color
                    );
                }
            }

            Ok(0)
        }
        Err(e) => {
            output::spinner_fail(&spinner, "Failed to fetch clouds");
            Err(e)
        }
    }
}
