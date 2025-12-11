//! # CLI Commands Module
//!
//! This module contains implementations for all CLI commands supported by
//! the Aikido API client.
//!
//! ## CI API Commands
//!
//! - [`apikey`]: Configure and store the Aikido CI API key
//! - [`scan`]: Run differential scans for pull request checks
//! - [`scan_release`]: Run release gating scans
//! - [`upload`]: Upload custom scan results
//!
//! ## Public API Commands
//!
//! - [`auth`]: Configure OAuth2 credentials for Public API
//! - [`workspace`]: Get workspace information
//! - [`users`]: List and get user details
//! - [`repos`]: List code repositories
//! - [`issues`]: List and export issues
//! - [`containers`]: List and get container details
//! - [`domains`]: Create, remove, and scan domains
//! - [`teams`]: List teams
//! - [`compliance`]: Get compliance status (SOC2, ISO 27001, NIS2)
//! - [`reports`]: Export PDF reports, list CI scans and activity log
//! - [`clouds`]: List connected cloud providers
//!
//! ## Command Structure
//!
//! Each command module provides:
//! - Argument structures using clap derive macros
//! - An `execute` function that performs the command logic
//! - Documentation for CLI usage
//!
//! ## Exit Codes
//!
//! All commands return an `i32` exit code:
//! - `0` - Success
//! - `1` - Error (invalid arguments, API failure, etc.)
//! - `10` - Scan completed but gate failed (issues found)

pub mod apikey;
pub mod auth;
pub mod clouds;
pub mod compliance;
pub mod containers;
pub mod domains;
pub mod issues;
pub mod repos;
pub mod reports;
pub mod scan;
pub mod scan_release;
pub mod teams;
pub mod upload;
pub mod users;
pub mod workspace;
