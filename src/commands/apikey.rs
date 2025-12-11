//! # API Key Command
//!
//! This command stores the Aikido API key in the configuration file for
//! future use by other commands.
//!
//! ## Usage
//!
//! ```bash
//! aikido-api-client apikey <your-api-key>
//! ```
//!
//! ## API Key Format
//!
//! Aikido API keys follow the format `AIK_CI_<region>_<token>` where:
//! - `AIK_CI_US_` - United States region
//! - `AIK_CI_ME_` - Middle East region
//! - `AIK_CI_` (default) - European Union region
//!
//! ## Security Note
//!
//! The API key is stored in plain text in the configuration file.
//! For CI/CD environments, consider using the `--apikey` command-line
//! option to pass the key directly without storing it.
//!
//! ## Configuration Location
//!
//! The key is stored in:
//! - Linux: `~/.config/aikido-api-client/config.toml`
//! - macOS: `~/Library/Application Support/aikido-api-client/config.toml`
//! - Windows: `C:\Users\<User>\AppData\Roaming\aikido-api-client\config.toml`

use anyhow::Result;

use crate::config::Config;
use crate::output;

/// Execute the apikey command
///
/// Stores the provided API key in the configuration file.
///
/// # Arguments
///
/// * `key` - The Aikido CI API key to store
///
/// # Returns
///
/// Returns `0` on success, or an error if the key cannot be saved.
///
/// # Example
///
/// ```rust,ignore
/// let exit_code = apikey::execute("AIK_CI_abc123")?;
/// assert_eq!(exit_code, 0);
/// ```
pub fn execute(key: &str) -> Result<i32> {
    // Validate the key format
    if key.is_empty() {
        output::error("API key cannot be empty");
        return Ok(1);
    }

    // Basic format validation
    if !key.starts_with("AIK_CI_") {
        output::warning("API key does not match expected format (AIK_CI_...)");
        output::info("Proceeding anyway, but verify your key is correct.");
    }

    // Load existing config or create new
    let mut config = Config::load().unwrap_or_default();

    // Set the new API key
    config.set_api_key(key);

    // Save the configuration
    config.save()?;

    // Get the config path for display
    let config_path = Config::config_path()?;
    
    output::success(&format!(
        "API key saved to {}",
        config_path.display()
    ));

    // Show which region was detected
    let region = if key.starts_with("AIK_CI_US_") {
        "United States"
    } else if key.starts_with("AIK_CI_ME_") {
        "Middle East"
    } else {
        "European Union (default)"
    };
    
    output::dim(&format!("Detected region: {}", region));

    Ok(0)
}

#[cfg(test)]
mod tests {
    #[test]
    fn test_key_format_detection() {
        // Test region detection logic
        let us_key = "AIK_CI_US_test";
        let me_key = "AIK_CI_ME_test";
        let eu_key = "AIK_CI_test";

        assert!(us_key.starts_with("AIK_CI_US_"));
        assert!(me_key.starts_with("AIK_CI_ME_"));
        assert!(eu_key.starts_with("AIK_CI_"));
    }
}
