//! # Reports Command
//!
//! Access reports, CI scans, and activity log from the Aikido Public API.

use anyhow::Result;
use clap::{Args, Subcommand};
use colored::Colorize;
use std::fs;

use crate::config::Config;
use crate::output;
use crate::public_api::PublicApiClient;

#[derive(Args, Debug)]
pub struct ReportsArgs {
    #[command(subcommand)]
    pub command: ReportsCommand,
}

#[derive(Subcommand, Debug)]
pub enum ReportsCommand {
    Pdf {
        #[arg(short, long, default_value = "aikido-report.pdf")]
        output: String,
    },

    CiScans {
        #[arg(long, default_value = "0")]
        page: u32,

        #[arg(long, default_value = "20")]
        per_page: u32,
    },

    ActivityLog {
        #[arg(long, default_value = "0")]
        page: u32,

        #[arg(long, default_value = "20")]
        per_page: u32,
    },
}

pub async fn execute(args: ReportsArgs) -> Result<i32> {
    let config = Config::load()?;
    let (client_id, client_secret) = config.oauth_credentials()?;

    let mut client = PublicApiClient::new(client_id, client_secret);

    match args.command {
        ReportsCommand::Pdf { output } => export_pdf(&mut client, output).await,
        ReportsCommand::CiScans { page, per_page } => list_ci_scans(&mut client, page, per_page).await,
        ReportsCommand::ActivityLog { page, per_page } => list_activity_log(&mut client, page, per_page).await,
    }
}

async fn export_pdf(client: &mut PublicApiClient, output_path: String) -> Result<i32> {
    let spinner = output::spinner("Exporting PDF report");

    match client.export_pdf_report().await {
        Ok(data) => {
            fs::write(&output_path, &data)?;
            output::spinner_success(&spinner, &format!("PDF saved to {}", output_path));
            println!(
                "\n{} Report exported to {}",
                "Success:".green().bold(),
                output_path.cyan()
            );
            Ok(0)
        }
        Err(e) => {
            output::spinner_fail(&spinner, "Failed to export PDF");
            Err(e)
        }
    }
}

async fn list_ci_scans(client: &mut PublicApiClient, page: u32, per_page: u32) -> Result<i32> {
    let spinner = output::spinner("Fetching CI scans");

    match client.list_ci_scans(Some(page), Some(per_page)).await {
        Ok(scans) => {
            output::spinner_success(&spinner, &format!("Found {} CI scans", scans.len()));

            if scans.is_empty() {
                println!("\n{}", "No CI scans found.".yellow());
            } else {
                println!("\n{}", "CI Scans".cyan().bold());
                println!("{}", "-".repeat(80));

                for scan in scans {
                    let gate_status = match scan.gate_passed {
                        Some(true) => "PASSED".green(),
                        Some(false) => "FAILED".red(),
                        None => "UNKNOWN".yellow(),
                    };

                    println!(
                        "{:<10} {:<15} {:<15} {}",
                        format!("[{}]", scan.id).dimmed(),
                        scan.status.unwrap_or_default(),
                        gate_status,
                        format!("repo: {}", scan.repository_id.unwrap_or(0)).dimmed()
                    );
                }
            }

            Ok(0)
        }
        Err(e) => {
            output::spinner_fail(&spinner, "Failed to fetch CI scans");
            Err(e)
        }
    }
}

async fn list_activity_log(client: &mut PublicApiClient, page: u32, per_page: u32) -> Result<i32> {
    let spinner = output::spinner("Fetching activity log");

    match client.list_activity_log(Some(page), Some(per_page)).await {
        Ok(entries) => {
            output::spinner_success(&spinner, &format!("Found {} log entries", entries.len()));

            if entries.is_empty() {
                println!("\n{}", "No activity log entries found.".yellow());
            } else {
                println!("\n{}", "Activity Log".cyan().bold());
                println!("{}", "-".repeat(80));

                for entry in entries {
                    println!(
                        "{:<10} {:<20} {}",
                        format!("[{}]", entry.id).dimmed(),
                        entry.action.unwrap_or_default().bold(),
                        entry.actor.unwrap_or_default()
                    );
                }
            }

            Ok(0)
        }
        Err(e) => {
            output::spinner_fail(&spinner, "Failed to fetch activity log");
            Err(e)
        }
    }
}
