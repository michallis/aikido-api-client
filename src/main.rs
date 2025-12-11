//! # Aikido API Client CLI
//!
//! A command-line interface for the Aikido Security API.
//!
//! This CLI tool supports both the CI API (for pipeline integrations) and
//! the Public API (for full workspace management).
//!
//! ## Installation
//!
//! ```bash
//! cargo install aikido-api-client
//! ```
//!
//! ## Quick Start
//!
//! ### CI API (for CI/CD pipelines)
//!
//! 1. Set your API key:
//!    ```bash
//!    aikido-api-client apikey <your-api-key>
//!    ```
//!
//! 2. Run a scan:
//!    ```bash
//!    aikido-api-client scan <repository_id> <base_commit> <head_commit>
//!    ```
//!
//! ### Public API (for workspace management)
//!
//! 1. Set your OAuth2 credentials:
//!    ```bash
//!    aikido-api-client auth <client_id> <client_secret>
//!    ```
//!
//! 2. Get workspace info:
//!    ```bash
//!    aikido-api-client workspace
//!    ```
//!
//! ## Exit Codes
//!
//! - `0` - Success (scan passed or command completed)
//! - `1` - Error (API unavailable, invalid arguments, etc.)
//! - `10` - Scan completed but gate failed (issues found)

use clap::{Parser, Subcommand};
use colored::Colorize;

mod api;
mod auth;
mod commands;
mod config;
mod output;
mod public_api;

use commands::{
    apikey, auth as auth_cmd, clouds, compliance, containers, domains, issues, repos, reports,
    scan, scan_release, teams, upload, users, workspace,
};

#[derive(Parser)]
#[command(name = "aikido-api-client")]
#[command(author = "Aikido Security")]
#[command(version = "2.0.0")]
#[command(about = "CLI client for the Aikido Security API", long_about = None)]
#[command(propagate_version = true)]
struct Cli {
    #[command(subcommand)]
    command: Commands,

    #[arg(short, long, global = true)]
    quiet: bool,

    #[arg(long, global = true)]
    debug: bool,

    #[arg(long, global = true)]
    plain_output: bool,

    #[arg(long, global = true)]
    apikey: Option<String>,
}

#[derive(Subcommand)]
enum Commands {
    #[command(about = "Configure your Aikido CI API key")]
    Apikey {
        key: String,
    },

    #[command(about = "Configure OAuth2 credentials for Public API")]
    Auth {
        client_id: String,
        client_secret: String,
    },

    #[command(about = "Run a differential scan for pull request checks")]
    Scan(scan::ScanArgs),

    #[command(name = "scan-release", about = "Run a release gating scan")]
    ScanRelease(scan_release::ScanReleaseArgs),

    #[command(about = "Upload custom scan results")]
    Upload(upload::UploadArgs),

    #[command(about = "Get workspace information")]
    Workspace,

    #[command(about = "List and manage users")]
    Users(users::UsersArgs),

    #[command(about = "List code repositories")]
    Repos(repos::ReposArgs),

    #[command(about = "List and view issue groups")]
    Issues(issues::IssuesArgs),

    #[command(about = "List and view containers")]
    Containers(containers::ContainersArgs),

    #[command(about = "Manage domains and APIs")]
    Domains(domains::DomainsArgs),

    #[command(about = "List teams")]
    Teams(teams::TeamsArgs),

    #[command(about = "Get compliance status (SOC2, ISO 27001, NIS2)")]
    Compliance(compliance::ComplianceArgs),

    #[command(about = "Access reports and activity log")]
    Reports(reports::ReportsArgs),

    #[command(about = "List connected cloud providers")]
    Clouds,
}

#[tokio::main]
async fn main() {
    let cli = Cli::parse();

    output::set_quiet(cli.quiet);
    output::set_debug(cli.debug);
    if cli.plain_output {
        colored::control::set_override(false);
    }

    let result = match cli.command {
        Commands::Apikey { key } => apikey::execute(&key),
        Commands::Auth { client_id, client_secret } => auth_cmd::execute(&client_id, &client_secret),
        Commands::Scan(args) => scan::execute(args, cli.apikey.as_deref()).await,
        Commands::ScanRelease(args) => scan_release::execute(args, cli.apikey.as_deref()).await,
        Commands::Upload(args) => upload::execute(args, cli.apikey.as_deref()).await,
        Commands::Workspace => workspace::execute().await,
        Commands::Users(args) => users::execute(args).await,
        Commands::Repos(args) => repos::execute(args).await,
        Commands::Issues(args) => issues::execute(args).await,
        Commands::Containers(args) => containers::execute(args).await,
        Commands::Domains(args) => domains::execute(args).await,
        Commands::Teams(args) => teams::execute(args).await,
        Commands::Compliance(args) => compliance::execute(args).await,
        Commands::Reports(args) => reports::execute(args).await,
        Commands::Clouds => clouds::execute().await,
    };

    match result {
        Ok(exit_code) => std::process::exit(exit_code),
        Err(e) => {
            eprintln!("{} {}", "Error:".red().bold(), e);
            std::process::exit(1);
        }
    }
}
