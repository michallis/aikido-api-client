//! # Teams Command
//!
//! List teams from the Aikido Public API.

use anyhow::Result;
use clap::Args;
use colored::Colorize;

use crate::config::Config;
use crate::output;
use crate::public_api::PublicApiClient;

#[derive(Args, Debug)]
pub struct TeamsArgs {
    #[arg(long, default_value = "0")]
    pub page: u32,

    #[arg(long, default_value = "20")]
    pub per_page: u32,
}

pub async fn execute(args: TeamsArgs) -> Result<i32> {
    let config = Config::load()?;
    let (client_id, client_secret) = config.oauth_credentials()?;

    let mut client = PublicApiClient::new(client_id, client_secret);

    let spinner = output::spinner("Fetching teams");

    match client.list_teams(Some(args.page), Some(args.per_page)).await {
        Ok(teams) => {
            output::spinner_success(&spinner, &format!("Found {} teams", teams.len()));

            if teams.is_empty() {
                println!("\n{}", "No teams found.".yellow());
            } else {
                println!("\n{}", "Teams".cyan().bold());
                println!("{}", "-".repeat(60));

                for team in teams {
                    println!(
                        "{:<8} {:<40} {}",
                        format!("[{}]", team.id).dimmed(),
                        team.name.bold(),
                        format!("{} members", team.member_count.unwrap_or(0)).dimmed()
                    );
                }
            }

            Ok(0)
        }
        Err(e) => {
            output::spinner_fail(&spinner, "Failed to fetch teams");
            Err(e)
        }
    }
}
