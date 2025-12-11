//! # Repos Command
//!
//! List code repositories from the Aikido Public API.

use anyhow::Result;
use clap::Args;
use colored::Colorize;

use crate::config::Config;
use crate::output;
use crate::public_api::{ListCodeReposOptions, PublicApiClient};

#[derive(Args, Debug)]
pub struct ReposArgs {
    #[arg(long, default_value = "0")]
    pub page: u32,

    #[arg(long, default_value = "20")]
    pub per_page: u32,

    #[arg(long)]
    pub include_inactive: bool,

    #[arg(long)]
    pub filter_name: Option<String>,

    #[arg(long)]
    pub filter_branch: Option<String>,
}

pub async fn execute(args: ReposArgs) -> Result<i32> {
    let config = Config::load()?;
    let (client_id, client_secret) = config.oauth_credentials()?;

    let mut client = PublicApiClient::new(client_id, client_secret);

    let spinner = output::spinner("Fetching code repositories");

    let options = ListCodeReposOptions {
        page: Some(args.page),
        per_page: Some(args.per_page),
        include_inactive: args.include_inactive,
        filter_name: args.filter_name,
        filter_branch: args.filter_branch,
    };

    match client.list_code_repositories(options).await {
        Ok(repos) => {
            output::spinner_success(&spinner, &format!("Found {} repositories", repos.len()));

            if repos.is_empty() {
                println!("\n{}", "No repositories found.".yellow());
            } else {
                println!("\n{}", "Code Repositories".cyan().bold());
                println!("{}", "-".repeat(80));

                for repo in repos {
                    println!(
                        "{:<8} {:<40} {:<15} {}",
                        format!("[{}]", repo.id).dimmed(),
                        repo.name.bold(),
                        repo.provider.cyan(),
                        repo.branch.unwrap_or_default()
                    );
                }
            }

            Ok(0)
        }
        Err(e) => {
            output::spinner_fail(&spinner, "Failed to fetch repositories");
            Err(e)
        }
    }
}
