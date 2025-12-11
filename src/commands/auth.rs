//! # Auth Command
//!
//! Store OAuth2 client credentials for the Aikido Public API.

use anyhow::Result;
use colored::Colorize;

use crate::config::Config;
use crate::output;

pub fn execute(client_id: &str, client_secret: &str) -> Result<i32> {
    let spinner = output::spinner("Storing OAuth2 credentials");

    let mut config = Config::load()?;
    config.set_oauth_credentials(client_id, client_secret);
    config.save()?;

    output::spinner_success(&spinner, "OAuth2 credentials stored successfully");

    println!(
        "\n{} Your OAuth2 credentials have been saved.",
        "Success:".green().bold()
    );
    println!(
        "You can now use the Public API commands like 'workspace', 'repos', 'issues', etc."
    );

    Ok(0)
}
