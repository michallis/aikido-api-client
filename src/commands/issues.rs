//! # Issues Command
//!
//! List and export issues from the Aikido Public API.

use anyhow::Result;
use clap::Args;
use colored::Colorize;

use crate::config::Config;
use crate::output;
use crate::public_api::PublicApiClient;

#[derive(Args, Debug)]
pub struct IssuesArgs {
    #[arg(long, default_value = "0")]
    pub page: u32,

    #[arg(long, default_value = "20")]
    pub per_page: u32,

    #[arg(long)]
    pub group_id: Option<i64>,
}

pub async fn execute(args: IssuesArgs) -> Result<i32> {
    let config = Config::load()?;
    let (client_id, client_secret) = config.oauth_credentials()?;

    let mut client = PublicApiClient::new(client_id, client_secret);

    if let Some(group_id) = args.group_id {
        return get_issue_group(&mut client, group_id).await;
    }

    let spinner = output::spinner("Fetching open issue groups");

    match client.list_open_issue_groups(Some(args.page), Some(args.per_page)).await {
        Ok(groups) => {
            output::spinner_success(&spinner, &format!("Found {} issue groups", groups.len()));

            if groups.is_empty() {
                println!("\n{}", "No open issue groups found.".green());
            } else {
                println!("\n{}", "Open Issue Groups".cyan().bold());
                println!("{}", "-".repeat(80));

                for group in groups {
                    let severity = group.severity.as_deref().unwrap_or("unknown");
                    let severity_colored = match severity.to_uppercase().as_str() {
                        "CRITICAL" => severity.red().bold(),
                        "HIGH" => severity.red(),
                        "MEDIUM" => severity.yellow(),
                        "LOW" => severity.blue(),
                        _ => severity.normal(),
                    };

                    println!(
                        "{:<8} {:<12} {:<50} {}",
                        format!("[{}]", group.id).dimmed(),
                        severity_colored,
                        group.title.unwrap_or_default(),
                        format!("({} issues)", group.issue_count.unwrap_or(0)).dimmed()
                    );
                }
            }

            Ok(0)
        }
        Err(e) => {
            output::spinner_fail(&spinner, "Failed to fetch issue groups");
            Err(e)
        }
    }
}

async fn get_issue_group(client: &mut PublicApiClient, group_id: i64) -> Result<i32> {
    let spinner = output::spinner(&format!("Fetching issue group {}", group_id));

    match client.get_issue_group(group_id).await {
        Ok(detail) => {
            output::spinner_success(&spinner, "Issue group details retrieved");

            println!("\n{}", "Issue Group Details".cyan().bold());
            println!("{}", "-".repeat(80));
            println!("{:<15} {}", "ID:".bold(), detail.id);
            if let Some(title) = detail.title {
                println!("{:<15} {}", "Title:".bold(), title);
            }
            if let Some(severity) = detail.severity {
                println!("{:<15} {}", "Severity:".bold(), severity);
            }
            if let Some(desc) = detail.description {
                println!("{:<15} {}", "Description:".bold(), desc);
            }

            if !detail.issues.is_empty() {
                println!("\n{}", "Issues:".bold());
                for issue in detail.issues {
                    println!(
                        "  - [{}] {}",
                        issue.id,
                        issue.title.unwrap_or_default()
                    );
                }
            }

            Ok(0)
        }
        Err(e) => {
            output::spinner_fail(&spinner, "Failed to fetch issue group");
            Err(e)
        }
    }
}
