//! # Users Command
//!
//! List users from the Aikido Public API.

use anyhow::Result;
use clap::Args;
use colored::Colorize;

use crate::config::Config;
use crate::output;
use crate::public_api::PublicApiClient;

#[derive(Args, Debug)]
pub struct UsersArgs {
    #[arg(long, default_value = "0")]
    pub page: u32,

    #[arg(long, default_value = "20")]
    pub per_page: u32,

    #[arg(long)]
    pub user_id: Option<i64>,
}

pub async fn execute(args: UsersArgs) -> Result<i32> {
    let config = Config::load()?;
    let (client_id, client_secret) = config.oauth_credentials()?;

    let mut client = PublicApiClient::new(client_id, client_secret);

    if let Some(user_id) = args.user_id {
        return get_user(&mut client, user_id).await;
    }

    let spinner = output::spinner("Fetching users");

    match client.list_users(Some(args.page), Some(args.per_page)).await {
        Ok(users) => {
            output::spinner_success(&spinner, &format!("Found {} users", users.len()));

            if users.is_empty() {
                println!("\n{}", "No users found.".yellow());
            } else {
                println!("\n{}", "Users".cyan().bold());
                println!("{}", "-".repeat(70));

                for user in users {
                    println!(
                        "{:<8} {:<30} {:<15} {}",
                        format!("[{}]", user.id).dimmed(),
                        user.email.bold(),
                        user.name.unwrap_or_default(),
                        user.role.unwrap_or_default().cyan()
                    );
                }
            }

            Ok(0)
        }
        Err(e) => {
            output::spinner_fail(&spinner, "Failed to fetch users");
            Err(e)
        }
    }
}

async fn get_user(client: &mut PublicApiClient, user_id: i64) -> Result<i32> {
    let spinner = output::spinner(&format!("Fetching user {}", user_id));

    match client.get_user(user_id).await {
        Ok(user) => {
            output::spinner_success(&spinner, "User details retrieved");

            println!("\n{}", "User Details".cyan().bold());
            println!("{}", "-".repeat(40));
            println!("{:<15} {}", "ID:".bold(), user.id);
            println!("{:<15} {}", "Email:".bold(), user.email);
            if let Some(name) = user.name {
                println!("{:<15} {}", "Name:".bold(), name);
            }
            if let Some(role) = user.role {
                println!("{:<15} {}", "Role:".bold(), role);
            }

            Ok(0)
        }
        Err(e) => {
            output::spinner_fail(&spinner, "Failed to fetch user");
            Err(e)
        }
    }
}
