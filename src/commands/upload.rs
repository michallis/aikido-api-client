//! # Upload Command
//!
//! The upload command allows uploading custom scan results from external
//! security scanners to Aikido.
//!
//! ## Supported Payload Types
//!
//! - `checkov` - Checkov infrastructure-as-code scan results
//! - `json-sbom` - JSON Software Bill of Materials
//!
//! ## Usage
//!
//! ```bash
//! aikido-api-client upload --repository-id <id> --type <type> --file <path>
//! ```
//!
//! ## Options
//!
//! - `--repository-id <id>` - Your Git provider's repository ID (required)
//! - `--type <type>` - Payload type: checkov or json-sbom (required)
//! - `--file <path>` - Path to the payload file (required)
//! - `--scan-id <id>` - Associate with an existing scan (optional)
//! - `--container-image-name <name>` - Container image name (optional)
//!
//! ## Example
//!
//! ```bash
//! # Upload Checkov results
//! aikido-api-client upload \
//!     --repository-id 12345 \
//!     --type checkov \
//!     --file checkov-results.json
//!
//! # Upload SBOM with scan association
//! aikido-api-client upload \
//!     --repository-id 12345 \
//!     --type json-sbom \
//!     --file sbom.json \
//!     --scan-id 67890
//! ```

use anyhow::{Context, Result};
use clap::Args;
use std::fs;
use std::path::PathBuf;

use crate::api::{AikidoClient, PayloadType, UploadOptions};
use crate::config;
use crate::output;

/// Command-line arguments for the upload command
#[derive(Args, Debug)]
pub struct UploadArgs {
    /// Repository ID from your Git provider
    #[arg(long = "repository-id", value_name = "ID", required = true)]
    pub repository_id: String,

    /// Type of payload being uploaded
    #[arg(long = "type", value_name = "TYPE", required = true)]
    pub payload_type: String,

    /// Path to the payload file
    #[arg(long = "file", value_name = "PATH", required = true)]
    pub file: PathBuf,

    /// Scan ID to associate results with
    #[arg(long = "scan-id", value_name = "ID")]
    pub scan_id: Option<i64>,

    /// Container image name for SBOM uploads
    #[arg(long = "container-image-name", value_name = "NAME")]
    pub container_image_name: Option<String>,
}

/// Execute the upload command
///
/// Reads the payload file and uploads it to Aikido.
///
/// # Arguments
///
/// * `args` - The parsed command-line arguments
/// * `cli_key` - Optional API key from command line
///
/// # Returns
///
/// Exit code: 0 for success, 1 for error.
pub async fn execute(args: UploadArgs, cli_key: Option<&str>) -> Result<i32> {
    // Get API key
    let api_key = config::get_api_key(cli_key)?;
    let client = AikidoClient::new(&api_key);

    // Parse payload type
    let payload_type: PayloadType = args
        .payload_type
        .parse()
        .map_err(|e: String| anyhow::anyhow!(e))?;

    // Read the payload file
    let spinner = output::spinner(&format!("Reading {}", args.file.display()));

    let payload = fs::read_to_string(&args.file)
        .with_context(|| format!("Failed to read file: {}", args.file.display()))?;

    // Validate the payload is valid JSON
    serde_json::from_str::<serde_json::Value>(&payload)
        .with_context(|| format!("File is not valid JSON: {}", args.file.display()))?;

    output::spinner_success(&spinner, &format!("Read {} bytes", payload.len()));

    // Build upload options
    let options = UploadOptions {
        scan_id: args.scan_id,
        repository_id: args.repository_id.clone(),
        container_image_name: args.container_image_name.clone(),
        payload_type,
        payload,
    };

    // Upload the payload
    let upload_spinner = output::spinner("Uploading custom scan results");

    match client.upload_custom_result(options).await {
        Ok(result) => {
            if result.success == 1 {
                output::spinner_success(&upload_spinner, "Upload completed successfully");
                Ok(0)
            } else {
                output::spinner_fail(&upload_spinner, "Upload failed");
                Ok(1)
            }
        }
        Err(e) => {
            output::spinner_fail(&upload_spinner, "Upload failed");
            Err(e)
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_payload_type_parsing() {
        assert!("checkov".parse::<PayloadType>().is_ok());
        assert!("json-sbom".parse::<PayloadType>().is_ok());
        assert!("invalid".parse::<PayloadType>().is_err());
    }
}
