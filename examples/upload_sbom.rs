//! # Upload SBOM Example
//!
//! This example demonstrates how to upload a Software Bill of Materials (SBOM)
//! to Aikido for container image scanning.
//!
//! ## Prerequisites
//!
//! 1. Get your CI API key from https://app.aikido.dev/settings/integrations/continuous-integration
//! 2. Set the `AIKIDO_API_KEY` environment variable
//! 3. Generate an SBOM using a tool like Syft:
//!    ```bash
//!    syft <image> -o json > sbom.json
//!    ```
//!
//! ## Usage
//!
//! ```bash
//! cargo run --example upload_sbom -- <repository_id> <sbom_file> <image_name>
//! ```

use aikido_api_client::api::{AikidoClient, PayloadType, UploadOptions};
use std::env;
use std::fs;

#[tokio::main]
async fn main() {
    let args: Vec<String> = env::args().collect();

    if args.len() < 4 {
        eprintln!("Usage: {} <repository_id> <sbom_file> <image_name>", args[0]);
        eprintln!();
        eprintln!("Example:");
        eprintln!("  {} 12345 sbom.json my-app", args[0]);
        std::process::exit(1);
    }

    let repository_id = &args[1];
    let sbom_file = &args[2];
    let image_name = &args[3];

    let api_key = env::var("AIKIDO_API_KEY")
        .expect("AIKIDO_API_KEY environment variable not set");

    println!("=== Aikido SBOM Upload ===");
    println!("Repository: {}", repository_id);
    println!("SBOM file: {}", sbom_file);
    println!("Image name: {}", image_name);
    println!();

    let sbom_content = match fs::read_to_string(sbom_file) {
        Ok(content) => content,
        Err(e) => {
            eprintln!("Failed to read SBOM file: {}", e);
            std::process::exit(1);
        }
    };

    let client = AikidoClient::new(&api_key);

    let options = UploadOptions {
        scan_id: None,
        repository_id: repository_id.to_string(),
        container_image_name: Some(image_name.to_string()),
        payload_type: PayloadType::JsonSbom,
        payload: sbom_content,
    };

    println!("Uploading SBOM...");

    match client.upload_custom_result(options).await {
        Ok(result) => {
            if result.success == 1 {
                println!("SBOM uploaded successfully!");
                println!("The results will appear in your Aikido dashboard.");
            } else {
                eprintln!("Upload returned unexpected result: {:?}", result);
                std::process::exit(1);
            }
        }
        Err(e) => {
            eprintln!("Failed to upload SBOM: {}", e);
            std::process::exit(1);
        }
    }
}
