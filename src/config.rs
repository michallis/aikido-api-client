//! # Configuration Management Module
//!
//! This module handles loading, saving, and managing configuration for the Aikido API client.
//! Configuration is stored in a TOML file in the user's config directory.
//!
//! ## Configuration File Location
//!
//! The configuration file is stored at:
//! - Linux: `~/.config/aikido-api-client/config.toml`
//! - macOS: `~/Library/Application Support/aikido-api-client/config.toml`
//! - Windows: `C:\Users\<User>\AppData\Roaming\aikido-api-client\config.toml`
//!
//! ## Configuration Format
//!
//! ```toml
//! [auth]
//! api_key = "AIK_CI_..."
//! ```
//!
//! ## Security Note
//!
//! The API key is stored in plain text. Ensure appropriate file permissions
//! are set on the configuration file. For CI/CD environments, consider using
//! the `--apikey` command-line option instead.

use anyhow::{Context, Result};
use serde::{Deserialize, Serialize};
use std::fs;
use std::path::PathBuf;

/// Application name used for config directory
const APP_NAME: &str = "aikido-api-client";

/// Configuration file name
const CONFIG_FILE: &str = "config.toml";

/// Main configuration structure
///
/// Contains all persisted settings for the Aikido API client.
///
/// # Example
///
/// ```rust,ignore
/// let config = Config::load()?;
/// let api_key = config.api_key()?;
/// ```
#[derive(Debug, Serialize, Deserialize, Default)]
pub struct Config {
    /// Authentication settings
    #[serde(default)]
    pub auth: AuthConfig,
}

/// Authentication configuration
///
/// Stores credentials for API access.
#[derive(Debug, Serialize, Deserialize, Default)]
pub struct AuthConfig {
    /// The Aikido CI API key (for CI API)
    #[serde(default)]
    pub api_key: Option<String>,

    /// OAuth2 client ID (for Public API)
    #[serde(default)]
    pub client_id: Option<String>,

    /// OAuth2 client secret (for Public API)
    #[serde(default)]
    pub client_secret: Option<String>,
}

impl Config {
    /// Get the path to the configuration directory
    ///
    /// Creates the directory if it doesn't exist.
    ///
    /// # Returns
    ///
    /// Path to the configuration directory.
    ///
    /// # Errors
    ///
    /// Returns an error if the config directory cannot be determined or created.
    pub fn config_dir() -> Result<PathBuf> {
        let config_dir = dirs::config_dir()
            .context("Could not determine config directory")?
            .join(APP_NAME);

        if !config_dir.exists() {
            fs::create_dir_all(&config_dir)
                .context("Failed to create config directory")?;
        }

        Ok(config_dir)
    }

    /// Get the full path to the configuration file
    ///
    /// # Returns
    ///
    /// Path to the config.toml file.
    pub fn config_path() -> Result<PathBuf> {
        Ok(Self::config_dir()?.join(CONFIG_FILE))
    }

    /// Load configuration from disk
    ///
    /// If the configuration file doesn't exist, returns a default configuration.
    ///
    /// # Example
    ///
    /// ```rust,ignore
    /// let config = Config::load()?;
    /// if let Some(key) = &config.auth.api_key {
    ///     println!("API key configured: {}...", &key[..10]);
    /// }
    /// ```
    ///
    /// # Errors
    ///
    /// Returns an error if the file exists but cannot be read or parsed.
    pub fn load() -> Result<Self> {
        let config_path = Self::config_path()?;

        if !config_path.exists() {
            return Ok(Self::default());
        }

        let contents = fs::read_to_string(&config_path)
            .context("Failed to read config file")?;

        let config: Config = toml::from_str(&contents)
            .context("Failed to parse config file")?;

        Ok(config)
    }

    /// Save configuration to disk
    ///
    /// Creates the configuration directory if it doesn't exist.
    /// Overwrites any existing configuration file.
    ///
    /// # Errors
    ///
    /// Returns an error if the file cannot be written.
    pub fn save(&self) -> Result<()> {
        let config_path = Self::config_path()?;

        let contents = toml::to_string_pretty(self)
            .context("Failed to serialize config")?;

        fs::write(&config_path, contents)
            .context("Failed to write config file")?;

        Ok(())
    }

    /// Get the configured API key
    ///
    /// # Returns
    ///
    /// The API key if configured, or an error if not set.
    ///
    /// # Errors
    ///
    /// Returns an error if no API key has been configured.
    pub fn api_key(&self) -> Result<&str> {
        self.auth
            .api_key
            .as_deref()
            .filter(|k| !k.is_empty())
            .context("No API key configured. Use 'aikido-api-client apikey <key>' to set one.")
    }

    /// Set the API key
    ///
    /// # Arguments
    ///
    /// * `key` - The API key to store
    pub fn set_api_key(&mut self, key: &str) {
        self.auth.api_key = Some(key.to_string());
    }

    /// Check if an API key is configured
    ///
    /// # Returns
    ///
    /// `true` if an API key is set and non-empty.
    pub fn has_api_key(&self) -> bool {
        self.auth
            .api_key
            .as_ref()
            .map(|k| !k.is_empty())
            .unwrap_or(false)
    }

    /// Set OAuth2 client credentials
    ///
    /// # Arguments
    ///
    /// * `client_id` - The OAuth2 client ID
    /// * `client_secret` - The OAuth2 client secret
    pub fn set_oauth_credentials(&mut self, client_id: &str, client_secret: &str) {
        self.auth.client_id = Some(client_id.to_string());
        self.auth.client_secret = Some(client_secret.to_string());
    }

    /// Get OAuth2 client credentials
    ///
    /// # Returns
    ///
    /// A tuple of (client_id, client_secret) if configured.
    ///
    /// # Errors
    ///
    /// Returns an error if OAuth credentials are not configured.
    pub fn oauth_credentials(&self) -> Result<(&str, &str)> {
        let client_id = self.auth
            .client_id
            .as_deref()
            .filter(|k| !k.is_empty())
            .context("No OAuth2 client ID configured. Use 'aikido-api-client auth <client_id> <client_secret>' to set one.")?;

        let client_secret = self.auth
            .client_secret
            .as_deref()
            .filter(|k| !k.is_empty())
            .context("No OAuth2 client secret configured. Use 'aikido-api-client auth <client_id> <client_secret>' to set one.")?;

        Ok((client_id, client_secret))
    }

    /// Check if OAuth2 credentials are configured
    ///
    /// # Returns
    ///
    /// `true` if both client ID and secret are set and non-empty.
    pub fn has_oauth_credentials(&self) -> bool {
        self.auth.client_id.as_ref().map(|k| !k.is_empty()).unwrap_or(false)
            && self.auth.client_secret.as_ref().map(|k| !k.is_empty()).unwrap_or(false)
    }
}

/// Get the API key to use for requests
///
/// Checks for an API key in the following order:
/// 1. Command-line `--apikey` option (if provided)
/// 2. Configuration file
///
/// # Arguments
///
/// * `cli_key` - Optional API key provided via command line
///
/// # Returns
///
/// The API key to use for authentication.
///
/// # Errors
///
/// Returns an error if no API key is available from either source.
pub fn get_api_key(cli_key: Option<&str>) -> Result<String> {
    // Command-line key takes precedence
    if let Some(key) = cli_key {
        if !key.is_empty() {
            return Ok(key.to_string());
        }
    }

    // Fall back to config file
    let config = Config::load()?;
    Ok(config.api_key()?.to_string())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_default_config() {
        let config = Config::default();
        assert!(!config.has_api_key());
    }

    #[test]
    fn test_set_api_key() {
        let mut config = Config::default();
        config.set_api_key("test_key");
        assert!(config.has_api_key());
        assert_eq!(config.api_key().unwrap(), "test_key");
    }
}
