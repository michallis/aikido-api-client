//! # OAuth2 Authentication Module
//!
//! This module handles OAuth2 authentication with the Aikido API.
//! It supports the Client Credentials flow for server-to-server communication.
//!
//! ## Authentication Flow
//!
//! 1. Obtain client credentials from Aikido integrations page
//! 2. Exchange credentials for an access token
//! 3. Use the access token in Bearer authorization header
//! 4. Refresh the token before expiration
//!
//! ## Example
//!
//! ```rust,ignore
//! use aikido_api_client::auth::TokenManager;
//!
//! let mut token_mgr = TokenManager::new("client_id", "client_secret");
//! let token = token_mgr.get_token().await?;
//! // Use token in Authorization: Bearer <token> header
//! ```

use anyhow::{Context, Result};
use serde::{Deserialize, Serialize};
use std::time::{Duration, Instant};

use crate::output;

const TOKEN_URL: &str = "https://app.aikido.dev/api/oauth/token";
const TOKEN_BUFFER_SECS: u64 = 60;

#[derive(Debug, Serialize)]
struct TokenRequest {
    grant_type: String,
    #[serde(skip_serializing_if = "Option::is_none")]
    code: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    redirect_uri: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    refresh_token: Option<String>,
}

#[derive(Debug, Deserialize)]
pub struct TokenResponse {
    pub access_token: String,
    pub expires_in: u64,
    pub token_type: String,
    #[serde(default)]
    pub refresh_token: Option<String>,
}

#[derive(Debug, Deserialize)]
struct TokenError {
    error: String,
    error_description: Option<String>,
}

pub struct TokenManager {
    client: reqwest::Client,
    client_id: String,
    client_secret: String,
    cached_token: Option<CachedToken>,
    refresh_token: Option<String>,
}

struct CachedToken {
    access_token: String,
    expires_at: Instant,
}

impl TokenManager {
    pub fn new(client_id: &str, client_secret: &str) -> Self {
        Self {
            client: reqwest::Client::new(),
            client_id: client_id.to_string(),
            client_secret: client_secret.to_string(),
            cached_token: None,
            refresh_token: None,
        }
    }

    pub fn with_refresh_token(mut self, refresh_token: &str) -> Self {
        self.refresh_token = Some(refresh_token.to_string());
        self
    }

    pub async fn get_token(&mut self) -> Result<String> {
        if let Some(ref cached) = self.cached_token {
            if Instant::now() < cached.expires_at {
                return Ok(cached.access_token.clone());
            }
        }

        output::debug("Fetching new access token");

        let token_response = if let Some(ref refresh_token) = self.refresh_token {
            self.refresh_access_token(refresh_token).await?
        } else {
            self.get_client_credentials_token().await?
        };

        if let Some(ref rt) = token_response.refresh_token {
            self.refresh_token = Some(rt.clone());
        }

        let expires_at = Instant::now() + Duration::from_secs(token_response.expires_in.saturating_sub(TOKEN_BUFFER_SECS));

        let access_token = token_response.access_token.clone();
        self.cached_token = Some(CachedToken {
            access_token: token_response.access_token,
            expires_at,
        });

        Ok(access_token)
    }

    async fn get_client_credentials_token(&self) -> Result<TokenResponse> {
        let auth = base64_encode(&format!("{}:{}", self.client_id, self.client_secret));

        let request = TokenRequest {
            grant_type: "client_credentials".to_string(),
            code: None,
            redirect_uri: None,
            refresh_token: None,
        };

        let response = self.client
            .post(TOKEN_URL)
            .header("Authorization", format!("Basic {}", auth))
            .header("Content-Type", "application/json")
            .json(&request)
            .send()
            .await
            .context("Failed to request access token")?;

        if !response.status().is_success() {
            let error: TokenError = response.json().await
                .unwrap_or(TokenError {
                    error: "unknown_error".to_string(),
                    error_description: Some("Failed to parse error response".to_string()),
                });
            anyhow::bail!(
                "Authentication failed: {} - {}",
                error.error,
                error.error_description.unwrap_or_default()
            );
        }

        response.json().await.context("Failed to parse token response")
    }

    async fn refresh_access_token(&self, refresh_token: &str) -> Result<TokenResponse> {
        let auth = base64_encode(&format!("{}:{}", self.client_id, self.client_secret));

        let request = TokenRequest {
            grant_type: "refresh_token".to_string(),
            code: None,
            redirect_uri: None,
            refresh_token: Some(refresh_token.to_string()),
        };

        let response = self.client
            .post(TOKEN_URL)
            .header("Authorization", format!("Basic {}", auth))
            .header("Content-Type", "application/json")
            .json(&request)
            .send()
            .await
            .context("Failed to refresh access token")?;

        if !response.status().is_success() {
            output::debug("Refresh token expired, falling back to client credentials");
            return self.get_client_credentials_token().await;
        }

        response.json().await.context("Failed to parse token response")
    }
}

fn base64_encode(input: &str) -> String {
    use std::io::Write;
    let mut buf = Vec::new();
    {
        let mut encoder = Base64Encoder::new(&mut buf);
        encoder.write_all(input.as_bytes()).unwrap();
    }
    String::from_utf8(buf).unwrap()
}

struct Base64Encoder<W: std::io::Write> {
    writer: W,
}

impl<W: std::io::Write> Base64Encoder<W> {
    fn new(writer: W) -> Self {
        Self { writer }
    }
}

impl<W: std::io::Write> std::io::Write for Base64Encoder<W> {
    fn write(&mut self, buf: &[u8]) -> std::io::Result<usize> {
        const ALPHABET: &[u8] = b"ABCDEFGHIJKLMNOPQRSTUVWXYZabcdefghijklmnopqrstuvwxyz0123456789+/";

        let mut i = 0;
        while i + 3 <= buf.len() {
            let n = ((buf[i] as u32) << 16) | ((buf[i + 1] as u32) << 8) | (buf[i + 2] as u32);
            self.writer.write_all(&[
                ALPHABET[(n >> 18 & 0x3f) as usize],
                ALPHABET[(n >> 12 & 0x3f) as usize],
                ALPHABET[(n >> 6 & 0x3f) as usize],
                ALPHABET[(n & 0x3f) as usize],
            ])?;
            i += 3;
        }

        let remaining = buf.len() - i;
        if remaining == 2 {
            let n = ((buf[i] as u32) << 16) | ((buf[i + 1] as u32) << 8);
            self.writer.write_all(&[
                ALPHABET[(n >> 18 & 0x3f) as usize],
                ALPHABET[(n >> 12 & 0x3f) as usize],
                ALPHABET[(n >> 6 & 0x3f) as usize],
                b'=',
            ])?;
        } else if remaining == 1 {
            let n = (buf[i] as u32) << 16;
            self.writer.write_all(&[
                ALPHABET[(n >> 18 & 0x3f) as usize],
                ALPHABET[(n >> 12 & 0x3f) as usize],
                b'=',
                b'=',
            ])?;
        }

        Ok(buf.len())
    }

    fn flush(&mut self) -> std::io::Result<()> {
        self.writer.flush()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_base64_encode() {
        assert_eq!(base64_encode("hello"), "aGVsbG8=");
        assert_eq!(base64_encode("hello world"), "aGVsbG8gd29ybGQ=");
        assert_eq!(base64_encode("test:secret"), "dGVzdDpzZWNyZXQ=");
    }
}
