//! # Domains Command
//!
//! Manage domains and APIs from the Aikido Public API.

use anyhow::Result;
use clap::{Args, Subcommand};
use colored::Colorize;

use crate::config::Config;
use crate::output;
use crate::public_api::{CreateDomainOptions, PublicApiClient};

#[derive(Args, Debug)]
pub struct DomainsArgs {
    #[command(subcommand)]
    pub command: DomainsCommand,
}

#[derive(Subcommand, Debug)]
pub enum DomainsCommand {
    Create {
        #[arg(value_name = "NAME")]
        name: String,

        #[arg(long, default_value = "rest")]
        domain_type: String,

        #[arg(long)]
        url: Option<String>,
    },

    Remove {
        #[arg(value_name = "DOMAIN_ID")]
        domain_id: i64,
    },

    Scan {
        #[arg(value_name = "DOMAIN_ID")]
        domain_id: i64,
    },
}

pub async fn execute(args: DomainsArgs) -> Result<i32> {
    let config = Config::load()?;
    let (client_id, client_secret) = config.oauth_credentials()?;

    let mut client = PublicApiClient::new(client_id, client_secret);

    match args.command {
        DomainsCommand::Create { name, domain_type, url } => {
            create_domain(&mut client, name, domain_type, url).await
        }
        DomainsCommand::Remove { domain_id } => {
            remove_domain(&mut client, domain_id).await
        }
        DomainsCommand::Scan { domain_id } => {
            start_domain_scan(&mut client, domain_id).await
        }
    }
}

async fn create_domain(
    client: &mut PublicApiClient,
    name: String,
    domain_type: String,
    url: Option<String>,
) -> Result<i32> {
    let spinner = output::spinner(&format!("Creating domain '{}'", name));

    let options = CreateDomainOptions {
        name: name.clone(),
        domain_type,
        url,
    };

    match client.create_domain(options).await {
        Ok(domain) => {
            output::spinner_success(&spinner, "Domain created successfully");

            println!("\n{}", "Domain Created".green().bold());
            println!("{:<15} {}", "ID:".bold(), domain.id);
            println!("{:<15} {}", "Name:".bold(), domain.name);

            Ok(0)
        }
        Err(e) => {
            output::spinner_fail(&spinner, "Failed to create domain");
            Err(e)
        }
    }
}

async fn remove_domain(client: &mut PublicApiClient, domain_id: i64) -> Result<i32> {
    let spinner = output::spinner(&format!("Removing domain {}", domain_id));

    match client.remove_domain(domain_id).await {
        Ok(()) => {
            output::spinner_success(&spinner, "Domain removed successfully");
            println!("\n{} Domain {} has been removed.", "Success:".green().bold(), domain_id);
            Ok(0)
        }
        Err(e) => {
            output::spinner_fail(&spinner, "Failed to remove domain");
            Err(e)
        }
    }
}

async fn start_domain_scan(client: &mut PublicApiClient, domain_id: i64) -> Result<i32> {
    let spinner = output::spinner(&format!("Starting scan for domain {}", domain_id));

    match client.start_domain_scan(domain_id).await {
        Ok(scan) => {
            output::spinner_success(&spinner, "Domain scan started");

            println!("\n{}", "Domain Scan Started".green().bold());
            println!("{:<15} {}", "Scan ID:".bold(), scan.scan_id);
            if let Some(status) = scan.status {
                println!("{:<15} {}", "Status:".bold(), status);
            }

            Ok(0)
        }
        Err(e) => {
            output::spinner_fail(&spinner, "Failed to start domain scan");
            Err(e)
        }
    }
}
