//! # Aikido Public API Client
//!
//! This module provides the HTTP client for the Aikido Public API.
//! The Public API uses OAuth2 Bearer token authentication and provides
//! access to workspace management, issues, repositories, and more.
//!
//! ## API Base URL
//!
//! `https://app.aikido.dev/api/public/v1`
//!
//! ## Authentication
//!
//! All requests require a Bearer token obtained via OAuth2 Client Credentials flow.

use anyhow::{Context, Result};
use serde::{Deserialize, Serialize};

use crate::auth::TokenManager;
use crate::output;

const API_BASE: &str = "https://app.aikido.dev/api/public/v1";

pub struct PublicApiClient {
    client: reqwest::Client,
    token_manager: TokenManager,
}

impl PublicApiClient {
    pub fn new(client_id: &str, client_secret: &str) -> Self {
        Self {
            client: reqwest::Client::new(),
            token_manager: TokenManager::new(client_id, client_secret),
        }
    }

    async fn get_auth_header(&mut self) -> Result<String> {
        let token = self.token_manager.get_token().await?;
        Ok(format!("Bearer {}", token))
    }

    pub async fn get_workspace_info(&mut self) -> Result<WorkspaceInfo> {
        let url = format!("{}/workspace", API_BASE);
        let auth = self.get_auth_header().await?;

        output::debug(&format!("GET {}", url));

        let response = self.client
            .get(&url)
            .header("Authorization", &auth)
            .header("Accept", "application/json")
            .send()
            .await
            .context("Failed to get workspace info")?;

        handle_response(response).await
    }

    pub async fn list_users(&mut self, page: Option<u32>, per_page: Option<u32>) -> Result<Vec<User>> {
        let url = format!("{}/users", API_BASE);
        let auth = self.get_auth_header().await?;

        output::debug(&format!("GET {}", url));

        let mut request = self.client
            .get(&url)
            .header("Authorization", &auth)
            .header("Accept", "application/json");

        if let Some(p) = page {
            request = request.query(&[("page", p.to_string())]);
        }
        if let Some(pp) = per_page {
            request = request.query(&[("per_page", pp.to_string())]);
        }

        let response = request.send().await.context("Failed to list users")?;
        handle_response(response).await
    }

    pub async fn get_user(&mut self, user_id: i64) -> Result<User> {
        let url = format!("{}/users/{}", API_BASE, user_id);
        let auth = self.get_auth_header().await?;

        output::debug(&format!("GET {}", url));

        let response = self.client
            .get(&url)
            .header("Authorization", &auth)
            .header("Accept", "application/json")
            .send()
            .await
            .context("Failed to get user")?;

        handle_response(response).await
    }

    pub async fn list_code_repositories(
        &mut self,
        options: ListCodeReposOptions,
    ) -> Result<Vec<CodeRepository>> {
        let url = format!("{}/repositories/code", API_BASE);
        let auth = self.get_auth_header().await?;

        output::debug(&format!("GET {}", url));

        let mut request = self.client
            .get(&url)
            .header("Authorization", &auth)
            .header("Accept", "application/json");

        if let Some(p) = options.page {
            request = request.query(&[("page", p.to_string())]);
        }
        if let Some(pp) = options.per_page {
            request = request.query(&[("per_page", pp.to_string())]);
        }
        if options.include_inactive {
            request = request.query(&[("include_inactive", "true")]);
        }
        if let Some(ref name) = options.filter_name {
            request = request.query(&[("filter_name", name)]);
        }
        if let Some(ref branch) = options.filter_branch {
            request = request.query(&[("filter_branch", branch)]);
        }

        let response = request.send().await.context("Failed to list code repositories")?;
        handle_response(response).await
    }

    pub async fn export_sbom(&mut self, repo_id: i64) -> Result<SbomExport> {
        let url = format!("{}/repositories/code/{}/sbom", API_BASE, repo_id);
        let auth = self.get_auth_header().await?;

        output::debug(&format!("GET {}", url));

        let response = self.client
            .get(&url)
            .header("Authorization", &auth)
            .header("Accept", "application/json")
            .send()
            .await
            .context("Failed to export SBOM")?;

        handle_response(response).await
    }

    pub async fn export_issues(&mut self, options: ExportIssuesOptions) -> Result<Vec<Issue>> {
        let url = format!("{}/issues/export", API_BASE);
        let auth = self.get_auth_header().await?;

        output::debug(&format!("GET {}", url));

        let mut request = self.client
            .get(&url)
            .header("Authorization", &auth)
            .header("Accept", "application/json");

        if let Some(ref severity) = options.severity {
            request = request.query(&[("severity", severity)]);
        }
        if let Some(ref status) = options.status {
            request = request.query(&[("status", status)]);
        }

        let response = request.send().await.context("Failed to export issues")?;
        handle_response(response).await
    }

    pub async fn list_open_issue_groups(
        &mut self,
        page: Option<u32>,
        per_page: Option<u32>,
    ) -> Result<Vec<IssueGroup>> {
        let url = format!("{}/open-issue-groups", API_BASE);
        let auth = self.get_auth_header().await?;

        output::debug(&format!("GET {}", url));

        let mut request = self.client
            .get(&url)
            .header("Authorization", &auth)
            .header("Accept", "application/json");

        if let Some(p) = page {
            request = request.query(&[("page", p.to_string())]);
        }
        if let Some(pp) = per_page {
            request = request.query(&[("per_page", pp.to_string())]);
        }

        let response = request.send().await.context("Failed to list open issue groups")?;
        handle_response(response).await
    }

    pub async fn get_issue_group(&mut self, group_id: i64) -> Result<IssueGroupDetail> {
        let url = format!("{}/issue-groups/{}", API_BASE, group_id);
        let auth = self.get_auth_header().await?;

        output::debug(&format!("GET {}", url));

        let response = self.client
            .get(&url)
            .header("Authorization", &auth)
            .header("Accept", "application/json")
            .send()
            .await
            .context("Failed to get issue group")?;

        handle_response(response).await
    }

    pub async fn list_containers(
        &mut self,
        page: Option<u32>,
        per_page: Option<u32>,
    ) -> Result<Vec<Container>> {
        let url = format!("{}/repositories/container", API_BASE);
        let auth = self.get_auth_header().await?;

        output::debug(&format!("GET {}", url));

        let mut request = self.client
            .get(&url)
            .header("Authorization", &auth)
            .header("Accept", "application/json");

        if let Some(p) = page {
            request = request.query(&[("page", p.to_string())]);
        }
        if let Some(pp) = per_page {
            request = request.query(&[("per_page", pp.to_string())]);
        }

        let response = request.send().await.context("Failed to list containers")?;
        handle_response(response).await
    }

    pub async fn get_container(&mut self, container_id: i64) -> Result<Container> {
        let url = format!("{}/repositories/container/{}", API_BASE, container_id);
        let auth = self.get_auth_header().await?;

        output::debug(&format!("GET {}", url));

        let response = self.client
            .get(&url)
            .header("Authorization", &auth)
            .header("Accept", "application/json")
            .send()
            .await
            .context("Failed to get container")?;

        handle_response(response).await
    }

    pub async fn create_domain(&mut self, options: CreateDomainOptions) -> Result<Domain> {
        let url = format!("{}/domains", API_BASE);
        let auth = self.get_auth_header().await?;

        output::debug(&format!("POST {}", url));

        let response = self.client
            .post(&url)
            .header("Authorization", &auth)
            .header("Content-Type", "application/json")
            .json(&options)
            .send()
            .await
            .context("Failed to create domain")?;

        handle_response(response).await
    }

    pub async fn remove_domain(&mut self, domain_id: i64) -> Result<()> {
        let url = format!("{}/domains/{}", API_BASE, domain_id);
        let auth = self.get_auth_header().await?;

        output::debug(&format!("DELETE {}", url));

        let response = self.client
            .delete(&url)
            .header("Authorization", &auth)
            .send()
            .await
            .context("Failed to remove domain")?;

        if !response.status().is_success() {
            let status = response.status();
            let text = response.text().await.unwrap_or_default();
            anyhow::bail!("Failed to remove domain: {} - {}", status, text);
        }

        Ok(())
    }

    pub async fn start_domain_scan(&mut self, domain_id: i64) -> Result<DomainScan> {
        let url = format!("{}/domains/{}/scan", API_BASE, domain_id);
        let auth = self.get_auth_header().await?;

        output::debug(&format!("POST {}", url));

        let response = self.client
            .post(&url)
            .header("Authorization", &auth)
            .header("Content-Type", "application/json")
            .send()
            .await
            .context("Failed to start domain scan")?;

        handle_response(response).await
    }

    pub async fn list_teams(&mut self, page: Option<u32>, per_page: Option<u32>) -> Result<Vec<Team>> {
        let url = format!("{}/teams", API_BASE);
        let auth = self.get_auth_header().await?;

        output::debug(&format!("GET {}", url));

        let mut request = self.client
            .get(&url)
            .header("Authorization", &auth)
            .header("Accept", "application/json");

        if let Some(p) = page {
            request = request.query(&[("page", p.to_string())]);
        }
        if let Some(pp) = per_page {
            request = request.query(&[("per_page", pp.to_string())]);
        }

        let response = request.send().await.context("Failed to list teams")?;
        handle_response(response).await
    }

    pub async fn list_ci_scans(
        &mut self,
        page: Option<u32>,
        per_page: Option<u32>,
    ) -> Result<Vec<CiScan>> {
        let url = format!("{}/ci-scans", API_BASE);
        let auth = self.get_auth_header().await?;

        output::debug(&format!("GET {}", url));

        let mut request = self.client
            .get(&url)
            .header("Authorization", &auth)
            .header("Accept", "application/json");

        if let Some(p) = page {
            request = request.query(&[("page", p.to_string())]);
        }
        if let Some(pp) = per_page {
            request = request.query(&[("per_page", pp.to_string())]);
        }

        let response = request.send().await.context("Failed to list CI scans")?;
        handle_response(response).await
    }

    pub async fn list_activity_log(
        &mut self,
        page: Option<u32>,
        per_page: Option<u32>,
    ) -> Result<Vec<ActivityLogEntry>> {
        let url = format!("{}/activity-log", API_BASE);
        let auth = self.get_auth_header().await?;

        output::debug(&format!("GET {}", url));

        let mut request = self.client
            .get(&url)
            .header("Authorization", &auth)
            .header("Accept", "application/json");

        if let Some(p) = page {
            request = request.query(&[("page", p.to_string())]);
        }
        if let Some(pp) = per_page {
            request = request.query(&[("per_page", pp.to_string())]);
        }

        let response = request.send().await.context("Failed to list activity log")?;
        handle_response(response).await
    }

    pub async fn export_pdf_report(&mut self) -> Result<Vec<u8>> {
        let url = format!("{}/reports/pdf", API_BASE);
        let auth = self.get_auth_header().await?;

        output::debug(&format!("GET {}", url));

        let response = self.client
            .get(&url)
            .header("Authorization", &auth)
            .send()
            .await
            .context("Failed to export PDF report")?;

        if !response.status().is_success() {
            let status = response.status();
            let text = response.text().await.unwrap_or_default();
            anyhow::bail!("Failed to export PDF: {} - {}", status, text);
        }

        response.bytes().await.map(|b| b.to_vec()).context("Failed to read PDF data")
    }

    pub async fn get_soc2_compliance(&mut self) -> Result<ComplianceOverview> {
        let url = format!("{}/compliance/soc2", API_BASE);
        let auth = self.get_auth_header().await?;

        output::debug(&format!("GET {}", url));

        let response = self.client
            .get(&url)
            .header("Authorization", &auth)
            .header("Accept", "application/json")
            .send()
            .await
            .context("Failed to get SOC2 compliance")?;

        handle_response(response).await
    }

    pub async fn get_iso27001_compliance(&mut self) -> Result<ComplianceOverview> {
        let url = format!("{}/compliance/iso27001", API_BASE);
        let auth = self.get_auth_header().await?;

        output::debug(&format!("GET {}", url));

        let response = self.client
            .get(&url)
            .header("Authorization", &auth)
            .header("Accept", "application/json")
            .send()
            .await
            .context("Failed to get ISO 27001 compliance")?;

        handle_response(response).await
    }

    pub async fn get_nis2_compliance(&mut self) -> Result<ComplianceOverview> {
        let url = format!("{}/compliance/nis2", API_BASE);
        let auth = self.get_auth_header().await?;

        output::debug(&format!("GET {}", url));

        let response = self.client
            .get(&url)
            .header("Authorization", &auth)
            .header("Accept", "application/json")
            .send()
            .await
            .context("Failed to get NIS2 compliance")?;

        handle_response(response).await
    }

    pub async fn list_clouds(&mut self) -> Result<Vec<Cloud>> {
        let url = format!("{}/clouds", API_BASE);
        let auth = self.get_auth_header().await?;

        output::debug(&format!("GET {}", url));

        let response = self.client
            .get(&url)
            .header("Authorization", &auth)
            .header("Accept", "application/json")
            .send()
            .await
            .context("Failed to list clouds")?;

        handle_response(response).await
    }

    pub async fn list_virtual_machines(&mut self) -> Result<Vec<VirtualMachine>> {
        let url = format!("{}/virtual-machines", API_BASE);
        let auth = self.get_auth_header().await?;

        output::debug(&format!("GET {}", url));

        let response = self.client
            .get(&url)
            .header("Authorization", &auth)
            .header("Accept", "application/json")
            .send()
            .await
            .context("Failed to list virtual machines")?;

        handle_response(response).await
    }

    pub async fn get_latest_local_scanner_version(&mut self) -> Result<LocalScannerInfo> {
        let url = format!("{}/local-scanner/version", API_BASE);
        let auth = self.get_auth_header().await?;

        output::debug(&format!("GET {}", url));

        let response = self.client
            .get(&url)
            .header("Authorization", &auth)
            .header("Accept", "application/json")
            .send()
            .await
            .context("Failed to get local scanner version")?;

        handle_response(response).await
    }
}

async fn handle_response<T: for<'de> Deserialize<'de>>(response: reqwest::Response) -> Result<T> {
    let status = response.status();

    if !status.is_success() {
        let text = response.text().await.unwrap_or_default();
        anyhow::bail!("API error ({}): {}", status, text);
    }

    response.json().await.context("Failed to parse API response")
}

#[derive(Debug, Default)]
pub struct ListCodeReposOptions {
    pub page: Option<u32>,
    pub per_page: Option<u32>,
    pub include_inactive: bool,
    pub filter_name: Option<String>,
    pub filter_branch: Option<String>,
}

#[derive(Debug, Default)]
pub struct ExportIssuesOptions {
    pub severity: Option<String>,
    pub status: Option<String>,
}

#[derive(Debug, Serialize)]
pub struct CreateDomainOptions {
    pub name: String,
    pub domain_type: String,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub url: Option<String>,
}

#[derive(Debug, Deserialize)]
pub struct WorkspaceInfo {
    pub id: i64,
    pub name: String,
    #[serde(default)]
    pub plan: Option<String>,
}

#[derive(Debug, Deserialize)]
pub struct User {
    pub id: i64,
    pub email: String,
    #[serde(default)]
    pub name: Option<String>,
    #[serde(default)]
    pub role: Option<String>,
}

#[derive(Debug, Deserialize)]
pub struct CodeRepository {
    pub id: i64,
    pub name: String,
    pub provider: String,
    #[serde(default)]
    pub external_repo_id: Option<String>,
    #[serde(default)]
    pub url: Option<String>,
    #[serde(default)]
    pub branch: Option<String>,
    #[serde(default)]
    pub last_scanned_at: Option<i64>,
    #[serde(default)]
    pub active: Option<bool>,
}

#[derive(Debug, Deserialize)]
pub struct SbomExport {
    #[serde(default)]
    pub packages: Vec<SbomPackage>,
}

#[derive(Debug, Deserialize)]
pub struct SbomPackage {
    pub name: String,
    #[serde(default)]
    pub version: Option<String>,
    #[serde(default)]
    pub license: Option<String>,
}

#[derive(Debug, Deserialize)]
pub struct Issue {
    pub id: i64,
    #[serde(default)]
    pub title: Option<String>,
    #[serde(default)]
    pub severity: Option<String>,
    #[serde(default)]
    pub status: Option<String>,
    #[serde(default)]
    pub issue_type: Option<String>,
}

#[derive(Debug, Deserialize)]
pub struct IssueGroup {
    pub id: i64,
    #[serde(default)]
    pub title: Option<String>,
    #[serde(default)]
    pub severity: Option<String>,
    #[serde(default)]
    pub issue_count: Option<i32>,
}

#[derive(Debug, Deserialize)]
pub struct IssueGroupDetail {
    pub id: i64,
    #[serde(default)]
    pub title: Option<String>,
    #[serde(default)]
    pub description: Option<String>,
    #[serde(default)]
    pub severity: Option<String>,
    #[serde(default)]
    pub issues: Vec<Issue>,
}

#[derive(Debug, Deserialize)]
pub struct Container {
    pub id: i64,
    pub name: String,
    #[serde(default)]
    pub image: Option<String>,
    #[serde(default)]
    pub tag: Option<String>,
    #[serde(default)]
    pub last_scanned_at: Option<i64>,
}

#[derive(Debug, Deserialize)]
pub struct Domain {
    pub id: i64,
    pub name: String,
    #[serde(default)]
    pub domain_type: Option<String>,
    #[serde(default)]
    pub url: Option<String>,
}

#[derive(Debug, Deserialize)]
pub struct DomainScan {
    pub scan_id: i64,
    #[serde(default)]
    pub status: Option<String>,
}

#[derive(Debug, Deserialize)]
pub struct Team {
    pub id: i64,
    pub name: String,
    #[serde(default)]
    pub member_count: Option<i32>,
}

#[derive(Debug, Deserialize)]
pub struct CiScan {
    pub id: i64,
    #[serde(default)]
    pub repository_id: Option<i64>,
    #[serde(default)]
    pub status: Option<String>,
    #[serde(default)]
    pub created_at: Option<i64>,
    #[serde(default)]
    pub gate_passed: Option<bool>,
}

#[derive(Debug, Deserialize)]
pub struct ActivityLogEntry {
    pub id: i64,
    #[serde(default)]
    pub action: Option<String>,
    #[serde(default)]
    pub actor: Option<String>,
    #[serde(default)]
    pub timestamp: Option<i64>,
}

#[derive(Debug, Deserialize)]
pub struct ComplianceOverview {
    #[serde(default)]
    pub score: Option<f64>,
    #[serde(default)]
    pub status: Option<String>,
    #[serde(default)]
    pub controls_passed: Option<i32>,
    #[serde(default)]
    pub controls_total: Option<i32>,
}

#[derive(Debug, Deserialize)]
pub struct Cloud {
    pub id: i64,
    #[serde(default)]
    pub name: Option<String>,
    #[serde(default)]
    pub provider: Option<String>,
    #[serde(default)]
    pub status: Option<String>,
}

#[derive(Debug, Deserialize)]
pub struct VirtualMachine {
    pub id: i64,
    #[serde(default)]
    pub name: Option<String>,
    #[serde(default)]
    pub hostname: Option<String>,
    #[serde(default)]
    pub os: Option<String>,
}

#[derive(Debug, Deserialize)]
pub struct LocalScannerInfo {
    #[serde(default)]
    pub version: Option<String>,
    #[serde(default)]
    pub download_url: Option<String>,
}
