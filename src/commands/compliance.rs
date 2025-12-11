//! # Compliance Command
//!
//! Get compliance status from the Aikido Public API.

use anyhow::Result;
use clap::Args;
use colored::Colorize;

use crate::config::Config;
use crate::output;
use crate::public_api::{ComplianceOverview, PublicApiClient};

#[derive(Args, Debug)]
pub struct ComplianceArgs {
    #[arg(value_name = "FRAMEWORK", default_value = "all")]
    pub framework: String,
}

pub async fn execute(args: ComplianceArgs) -> Result<i32> {
    let config = Config::load()?;
    let (client_id, client_secret) = config.oauth_credentials()?;

    let mut client = PublicApiClient::new(client_id, client_secret);

    match args.framework.to_lowercase().as_str() {
        "soc2" => get_soc2(&mut client).await,
        "iso27001" | "iso" => get_iso27001(&mut client).await,
        "nis2" => get_nis2(&mut client).await,
        "all" => get_all_compliance(&mut client).await,
        _ => {
            println!(
                "{} Unknown framework '{}'. Valid options: soc2, iso27001, nis2, all",
                "Error:".red().bold(),
                args.framework
            );
            Ok(1)
        }
    }
}

async fn get_all_compliance(client: &mut PublicApiClient) -> Result<i32> {
    let spinner = output::spinner("Fetching compliance status");

    let soc2 = client.get_soc2_compliance().await.ok();
    let iso = client.get_iso27001_compliance().await.ok();
    let nis2 = client.get_nis2_compliance().await.ok();

    output::spinner_success(&spinner, "Compliance status retrieved");

    println!("\n{}", "Compliance Overview".cyan().bold());
    println!("{}", "=".repeat(60));

    if let Some(c) = soc2 {
        print_compliance("SOC2", &c);
    }
    if let Some(c) = iso {
        print_compliance("ISO 27001", &c);
    }
    if let Some(c) = nis2 {
        print_compliance("NIS2", &c);
    }

    Ok(0)
}

async fn get_soc2(client: &mut PublicApiClient) -> Result<i32> {
    let spinner = output::spinner("Fetching SOC2 compliance");

    match client.get_soc2_compliance().await {
        Ok(c) => {
            output::spinner_success(&spinner, "SOC2 compliance retrieved");
            println!("\n{}", "SOC2 Compliance".cyan().bold());
            print_compliance_details(&c);
            Ok(0)
        }
        Err(e) => {
            output::spinner_fail(&spinner, "Failed to fetch SOC2 compliance");
            Err(e)
        }
    }
}

async fn get_iso27001(client: &mut PublicApiClient) -> Result<i32> {
    let spinner = output::spinner("Fetching ISO 27001 compliance");

    match client.get_iso27001_compliance().await {
        Ok(c) => {
            output::spinner_success(&spinner, "ISO 27001 compliance retrieved");
            println!("\n{}", "ISO 27001 Compliance".cyan().bold());
            print_compliance_details(&c);
            Ok(0)
        }
        Err(e) => {
            output::spinner_fail(&spinner, "Failed to fetch ISO 27001 compliance");
            Err(e)
        }
    }
}

async fn get_nis2(client: &mut PublicApiClient) -> Result<i32> {
    let spinner = output::spinner("Fetching NIS2 compliance");

    match client.get_nis2_compliance().await {
        Ok(c) => {
            output::spinner_success(&spinner, "NIS2 compliance retrieved");
            println!("\n{}", "NIS2 Compliance".cyan().bold());
            print_compliance_details(&c);
            Ok(0)
        }
        Err(e) => {
            output::spinner_fail(&spinner, "Failed to fetch NIS2 compliance");
            Err(e)
        }
    }
}

fn print_compliance(name: &str, c: &ComplianceOverview) {
    let score = c.score.unwrap_or(0.0);
    let score_color = if score >= 80.0 {
        score.to_string().green()
    } else if score >= 50.0 {
        score.to_string().yellow()
    } else {
        score.to_string().red()
    };

    let passed = c.controls_passed.unwrap_or(0);
    let total = c.controls_total.unwrap_or(0);

    println!(
        "\n{:<15} {:<10} {}/{}",
        name.bold(),
        score_color,
        passed,
        total
    );
}

fn print_compliance_details(c: &ComplianceOverview) {
    println!("{}", "-".repeat(40));

    if let Some(score) = c.score {
        let score_color = if score >= 80.0 {
            format!("{:.1}%", score).green()
        } else if score >= 50.0 {
            format!("{:.1}%", score).yellow()
        } else {
            format!("{:.1}%", score).red()
        };
        println!("{:<20} {}", "Score:".bold(), score_color);
    }

    if let Some(status) = &c.status {
        println!("{:<20} {}", "Status:".bold(), status);
    }

    if let Some(passed) = c.controls_passed {
        if let Some(total) = c.controls_total {
            println!("{:<20} {}/{}", "Controls:".bold(), passed, total);
        }
    }
}
