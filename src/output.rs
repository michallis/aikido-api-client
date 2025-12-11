//! # Console Output Module
//!
//! This module provides utilities for formatted console output including:
//! - Colored text output
//! - Progress spinners for long-running operations
//! - Debug logging
//! - Quiet mode support
//!
//! ## Features
//!
//! - **Quiet Mode**: Suppress all output when `--quiet` flag is used
//! - **Debug Mode**: Show additional diagnostic information with `--debug`
//! - **Colored Output**: Status messages with appropriate colors (can be disabled with `--plain-output`)
//! - **Spinners**: Visual feedback during API polling operations
//!
//! ## Example
//!
//! ```rust,ignore
//! use aikido_api_client::output;
//!
//! output::info("Starting scan...");
//! let spinner = output::spinner("Waiting for results");
//! // ... do work ...
//! spinner.finish_with_message("Scan complete!");
//! ```

use colored::Colorize;
use indicatif::{ProgressBar, ProgressStyle};
use std::sync::atomic::{AtomicBool, Ordering};
use std::time::Duration;

/// Global flag for quiet mode (suppress output)
static QUIET: AtomicBool = AtomicBool::new(false);

/// Global flag for debug mode (verbose output)
static DEBUG: AtomicBool = AtomicBool::new(false);

/// Enable or disable quiet mode
///
/// When quiet mode is enabled, all output functions become no-ops.
/// This is useful for CI environments where only exit codes matter.
///
/// # Arguments
///
/// * `enabled` - Whether to enable quiet mode
pub fn set_quiet(enabled: bool) {
    QUIET.store(enabled, Ordering::Relaxed);
}

/// Check if quiet mode is enabled
pub fn is_quiet() -> bool {
    QUIET.load(Ordering::Relaxed)
}

/// Enable or disable debug mode
///
/// When debug mode is enabled, additional diagnostic information
/// is printed including API requests and responses.
///
/// # Arguments
///
/// * `enabled` - Whether to enable debug mode
pub fn set_debug(enabled: bool) {
    DEBUG.store(enabled, Ordering::Relaxed);
}

/// Check if debug mode is enabled
pub fn is_debug() -> bool {
    DEBUG.load(Ordering::Relaxed)
}

/// Print an informational message
///
/// Standard output for general information. Respects quiet mode.
///
/// # Arguments
///
/// * `message` - The message to print
///
/// # Example
///
/// ```rust,ignore
/// output::info("Starting security scan...");
/// ```
pub fn info(message: &str) {
    if !is_quiet() {
        println!("{}", message);
    }
}

/// Print a success message in green
///
/// Used for successful operations and positive outcomes.
///
/// # Arguments
///
/// * `message` - The message to print
///
/// # Example
///
/// ```rust,ignore
/// output::success("Scan completed, no issues found!");
/// ```
pub fn success(message: &str) {
    if !is_quiet() {
        println!("{} {}", "✓".green().bold(), message.green());
    }
}

/// Print an error message in red
///
/// Used for error conditions and failures.
/// Note: This still respects quiet mode - for critical errors
/// that must always be shown, use eprintln! directly.
///
/// # Arguments
///
/// * `message` - The error message to print
///
/// # Example
///
/// ```rust,ignore
/// output::error("Failed to connect to API");
/// ```
pub fn error(message: &str) {
    if !is_quiet() {
        eprintln!("{} {}", "✗".red().bold(), message.red());
    }
}

/// Print a warning message in yellow
///
/// Used for non-critical issues and warnings.
///
/// # Arguments
///
/// * `message` - The warning message to print
///
/// # Example
///
/// ```rust,ignore
/// output::warning("API rate limit approaching");
/// ```
pub fn warning(message: &str) {
    if !is_quiet() {
        println!("{} {}", "⚠".yellow().bold(), message.yellow());
    }
}

/// Print a debug message
///
/// Only prints when debug mode is enabled. Used for diagnostic
/// information during troubleshooting.
///
/// # Arguments
///
/// * `message` - The debug message to print
///
/// # Example
///
/// ```rust,ignore
/// output::debug(&format!("API response: {:?}", response));
/// ```
pub fn debug(message: &str) {
    if is_debug() && !is_quiet() {
        println!("{} {}", "[DEBUG]".dimmed(), message.dimmed());
    }
}

/// Print a secondary/dimmed message
///
/// Used for supplementary information that's less important
/// than the main output.
///
/// # Arguments
///
/// * `message` - The message to print
///
/// # Example
///
/// ```rust,ignore
/// output::dim("* Diff URL: https://app.aikido.dev/diff/123");
/// ```
pub fn dim(message: &str) {
    if !is_quiet() {
        println!("{}", message.dimmed());
    }
}

/// Create a progress spinner
///
/// Returns a spinner that can be used to show progress during
/// long-running operations like API polling.
///
/// # Arguments
///
/// * `message` - The initial message to display
///
/// # Returns
///
/// A `ProgressBar` configured as a spinner. If quiet mode is enabled,
/// returns a hidden spinner.
///
/// # Example
///
/// ```rust,ignore
/// let spinner = output::spinner("Waiting for scan to complete");
/// // ... poll API ...
/// spinner.set_message("Polling for results (5)");
/// // ... when done ...
/// spinner.finish_with_message("Scan complete!");
/// ```
pub fn spinner(message: &str) -> ProgressBar {
    if is_quiet() {
        let pb = ProgressBar::hidden();
        return pb;
    }

    let pb = ProgressBar::new_spinner();
    pb.set_style(
        ProgressStyle::default_spinner()
            .tick_strings(&["⠋", "⠙", "⠹", "⠸", "⠼", "⠴", "⠦", "⠧", "⠇", "⠏"])
            .template("{spinner:.cyan} {msg}")
            .expect("Invalid spinner template"),
    );
    pb.set_message(message.to_string());
    pb.enable_steady_tick(Duration::from_millis(100));
    pb
}

/// Finish a spinner with a success message
///
/// Stops the spinner and displays a green checkmark with the message.
///
/// # Arguments
///
/// * `spinner` - The spinner to finish
/// * `message` - The success message to display
pub fn spinner_success(spinner: &ProgressBar, message: &str) {
    if !is_quiet() {
        spinner.finish_with_message(format!("{} {}", "✓".green().bold(), message.green()));
    } else {
        spinner.finish_and_clear();
    }
}

/// Finish a spinner with a failure message
///
/// Stops the spinner and displays a red X with the message.
///
/// # Arguments
///
/// * `spinner` - The spinner to finish
/// * `message` - The failure message to display
pub fn spinner_fail(spinner: &ProgressBar, message: &str) {
    if !is_quiet() {
        spinner.finish_with_message(format!("{} {}", "✗".red().bold(), message.red()));
    } else {
        spinner.finish_and_clear();
    }
}

/// Print scan result details
///
/// Formats and prints the details from a completed scan including
/// issue counts and links.
///
/// # Arguments
///
/// * `open_issues` - Number of open issues found (optional)
/// * `issue_links` - Links to individual issues (optional)
/// * `diff_url` - URL to view the diff in Aikido (optional)
pub fn print_scan_results(
    open_issues: Option<i32>,
    issue_links: Option<&[String]>,
    diff_url: Option<&str>,
) {
    if is_quiet() {
        return;
    }

    if let Some(count) = open_issues {
        dim(&format!("Open issues found: {}", count.to_string().bold()));
    }

    if let Some(links) = issue_links {
        for link in links {
            dim(&format!("- {}", link));
        }
    }

    if let Some(url) = diff_url {
        dim(&format!("* Diff URL: {}", url));
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_quiet_mode() {
        set_quiet(true);
        assert!(is_quiet());
        set_quiet(false);
        assert!(!is_quiet());
    }

    #[test]
    fn test_debug_mode() {
        set_debug(true);
        assert!(is_debug());
        set_debug(false);
        assert!(!is_debug());
    }
}
