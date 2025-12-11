//! # Containers Command
//!
//! List containers from the Aikido Public API.

use anyhow::Result;
use clap::Args;
use colored::Colorize;

use crate::config::Config;
use crate::output;
use crate::public_api::PublicApiClient;

#[derive(Args, Debug)]
pub struct ContainersArgs {
    #[arg(long, default_value = "0")]
    pub page: u32,

    #[arg(long, default_value = "20")]
    pub per_page: u32,

    #[arg(long)]
    pub container_id: Option<i64>,
}

pub async fn execute(args: ContainersArgs) -> Result<i32> {
    let config = Config::load()?;
    let (client_id, client_secret) = config.oauth_credentials()?;

    let mut client = PublicApiClient::new(client_id, client_secret);

    if let Some(container_id) = args.container_id {
        return get_container(&mut client, container_id).await;
    }

    let spinner = output::spinner("Fetching containers");

    match client.list_containers(Some(args.page), Some(args.per_page)).await {
        Ok(containers) => {
            output::spinner_success(&spinner, &format!("Found {} containers", containers.len()));

            if containers.is_empty() {
                println!("\n{}", "No containers found.".yellow());
            } else {
                println!("\n{}", "Containers".cyan().bold());
                println!("{}", "-".repeat(80));

                for container in containers {
                    println!(
                        "{:<8} {:<40} {}",
                        format!("[{}]", container.id).dimmed(),
                        container.name.bold(),
                        container.image.unwrap_or_default()
                    );
                }
            }

            Ok(0)
        }
        Err(e) => {
            output::spinner_fail(&spinner, "Failed to fetch containers");
            Err(e)
        }
    }
}

async fn get_container(client: &mut PublicApiClient, container_id: i64) -> Result<i32> {
    let spinner = output::spinner(&format!("Fetching container {}", container_id));

    match client.get_container(container_id).await {
        Ok(container) => {
            output::spinner_success(&spinner, "Container details retrieved");

            println!("\n{}", "Container Details".cyan().bold());
            println!("{}", "-".repeat(80));
            println!("{:<15} {}", "ID:".bold(), container.id);
            println!("{:<15} {}", "Name:".bold(), container.name);
            if let Some(image) = container.image {
                println!("{:<15} {}", "Image:".bold(), image);
            }
            if let Some(tag) = container.tag {
                println!("{:<15} {}", "Tag:".bold(), tag);
            }

            Ok(0)
        }
        Err(e) => {
            output::spinner_fail(&spinner, "Failed to fetch container");
            Err(e)
        }
    }
}
