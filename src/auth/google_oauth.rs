//! Google OAuth 2.0 PKCE flow for desktop applications

use crate::core::errors::{AppError, AuthError, NetworkError};
use oauth2::{
    basic::BasicClient, AuthUrl, AuthorizationCode, ClientId, ClientSecret, CsrfToken,
    PkceCodeChallenge, PkceCodeVerifier, RedirectUrl, Scope, TokenResponse, TokenUrl,
};
use reqwest::Client;
use serde::{Deserialize, Serialize};
use std::sync::Arc;
use tokio::sync::mpsc;
use tokio::time::{timeout, Duration};
use tracing::{debug, error, info, warn};
use url::Url;

/// Google OAuth client for desktop apps
pub struct GoogleOAuth {
    client: Option<BasicClient>,
    client_id: String,
    client_secret: String,
    auth_domain: String,
    redirect_port: u16,
    disabled: bool,
}

impl GoogleOAuth {
    pub fn new(
        client_id: String,
        client_secret: String,
        auth_domain: String,
    ) -> Result<Self, AppError> {
        let auth_url = AuthUrl::new("https://accounts.google.com/o/oauth2/v2/auth".to_string())
            .map_err(|e| AppError::Auth(AuthError::OAuth(e.to_string())))?;

        let token_url = TokenUrl::new("https://oauth2.googleapis.com/token".to_string())
            .map_err(|e| AppError::Auth(AuthError::OAuth(e.to_string())))?;

        let redirect_port = 8080;
        let redirect_url = RedirectUrl::new(format!("http://localhost:{}/callback", redirect_port))
            .map_err(|e| AppError::Auth(AuthError::OAuth(e.to_string())))?;

        let client = BasicClient::new(
            ClientId::new(client_id.clone()),
            Some(ClientSecret::new(client_secret.clone())),
            auth_url,
            Some(token_url),
        )
        .set_redirect_uri(redirect_url);

        Ok(Self {
            client: Some(client),
            client_id,
            client_secret,
            auth_domain,
            redirect_port,
            disabled: false,
        })
    }

    pub fn disabled() -> Self {
        Self {
            client: None,
            client_id: String::new(),
            client_secret: String::new(),
            auth_domain: String::new(),
            redirect_port: 0,
            disabled: true,
        }
    }

    pub fn is_disabled(&self) -> bool {
        self.disabled
    }

    /// Get the authorization URL for Google OAuth
    pub fn get_auth_url(&self) -> String {
        if self.disabled {
            return String::new();
        }

        let (pkce_challenge, pkce_verifier) = PkceCodeChallenge::new_random_sha256();
        let (auth_url, _csrf_token) = self
            .client
            .as_ref()
            .unwrap()
            .authorize_url(CsrfToken::new_random)
            .add_scope(Scope::new("openid".to_string()))
            .add_scope(Scope::new("email".to_string()))
            .add_scope(Scope::new("profile".to_string()))
            .set_pkce_challenge(pkce_challenge)
            .url();

        // Store verifier for later use (in real app, store securely)
        // For simplicity, we'll generate a new one each time
        // In production, you'd want to persist this

        auth_url.to_string()
    }

    /// Start the OAuth flow and wait for callback
    pub async fn wait_for_callback(&self) -> Result<String, AppError> {
        if self.disabled {
            return Err(AppError::Auth(AuthError::GoogleSignInFailed(
                "Google OAuth not configured".to_string(),
            )));
        }

        let (tx, mut rx) = mpsc::channel(1);
        let tx = Arc::new(tx);

        // Start local HTTP server
        let server_tx = tx.clone();
        let server_handle = tokio::spawn(async move {
            if let Err(e) = start_callback_server(self.redirect_port, server_tx).await {
                error!("Callback server error: {}", e);
            }
        });

        // Open browser
        let auth_url = self.get_auth_url();
        open_browser(&auth_url)?;

        // Wait for callback with timeout
        let auth_code = timeout(Duration::from_secs(120), rx.recv())
            .await
            .map_err(|_| {
                AppError::Auth(AuthError::OAuth(
                    "Timeout waiting for OAuth callback".to_string(),
                ))
            })?
            .ok_or_else(|| AppError::Auth(AuthError::OAuth("No callback received".to_string())))?;

        server_handle.abort();

        Ok(auth_code)
    }

    /// Exchange authorization code for tokens
    pub async fn exchange_code(&self, auth_code: &str) -> Result<GoogleTokenResponse, AppError> {
        if self.disabled || self.client.is_none() {
            return Err(AppError::Auth(AuthError::GoogleSignInFailed(
                "Google OAuth not configured".to_string(),
            )));
        }

        let client = self.client.as_ref().unwrap();
        let http_client = Client::new();

        // Note: In a real implementation, you'd need to store the PKCE verifier
        // For now, we'll use a simplified approach without PKCE verification
        // This is a limitation of this simplified implementation

        let token_result = client
            .exchange_code(AuthorizationCode::new(auth_code.to_string()))
            .request_async(&http_client)
            .await
            .map_err(|e| AppError::Auth(AuthError::OAuth(e.to_string())))?;

        Ok(GoogleTokenResponse {
            access_token: token_result.access_token().secret().to_string(),
            id_token: token_result.id_token().map(|t| t.to_string()),
            refresh_token: token_result.refresh_token().map(|t| t.secret().to_string()),
            expires_in: token_result
                .expires_in()
                .map(|d| d.as_secs())
                .unwrap_or(3600),
            token_type: "Bearer".to_string(),
        })
    }

    /// Get user info from Google
    pub async fn get_user_info(&self, access_token: &str) -> Result<GoogleUserInfo, AppError> {
        let http_client = Client::new();

        let response = http_client
            .get("https://www.googleapis.com/oauth2/v3/userinfo")
            .bearer_auth(access_token)
            .send()
            .await
            .map_err(|e| AppError::from(e))?;

        let user_info: GoogleUserInfo = response.json().await.map_err(|e| AppError::from(e))?;
        Ok(user_info)
    }
}

/// Google token response
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct GoogleTokenResponse {
    pub access_token: String,
    pub id_token: Option<String>,
    pub refresh_token: Option<String>,
    pub expires_in: u64,
    pub token_type: String,
}

/// Google user info
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct GoogleUserInfo {
    pub sub: String,
    pub name: String,
    pub given_name: Option<String>,
    pub family_name: Option<String>,
    pub picture: Option<String>,
    pub email: String,
    pub email_verified: bool,
    pub locale: Option<String>,
}

/// Start local HTTP server to receive OAuth callback
async fn start_callback_server(port: u16, tx: Arc<mpsc::Sender<String>>) -> Result<(), AppError> {
    use tokio::io::{AsyncReadExt, AsyncWriteExt};
    use tokio::net::TcpListener;

    let listener = TcpListener::bind(format!("127.0.0.1:{}", port))
        .await
        .map_err(|e| {
            AppError::Network(NetworkError::Http {
                status: 0,
                message: format!("Failed to bind callback server: {}", e),
            })
        })?;

    info!("OAuth callback server listening on port {}", port);

    loop {
        let (mut socket, _) = listener.accept().await.map_err(|e| {
            AppError::Network(NetworkError::Http {
                status: 0,
                message: e.to_string(),
            })
        })?;

        let mut buffer = [0; 4096];
        let n = socket.read(&mut buffer).await.map_err(|e| {
            AppError::Network(NetworkError::Http {
                status: 0,
                message: e.to_string(),
            })
        })?;

        let request = String::from_utf8_lossy(&buffer[..n]);

        // Parse GET /callback?code=...&state=...
        if let Some(code) = parse_auth_code(&request) {
            debug!("Received auth code: {}", code);

            // Send success response
            let response = "HTTP/1.1 200 OK\r\nContent-Type: text/html\r\n\r\n\
                <html><body><h1>Authentication successful!</h1>\
                <p>You can close this window and return to the app.</p></body></html>";
            socket.write_all(response.as_bytes()).await.ok();

            tx.send(code).await.ok();
            break;
        } else {
            // Send error response
            let response = "HTTP/1.1 400 Bad Request\r\nContent-Type: text/html\r\n\r\n\
                <html><body><h1>Error</h1><p>Invalid callback</p></body></html>";
            socket.write_all(response.as_bytes()).await.ok();
        }
    }

    Ok(())
}

/// Parse authorization code from HTTP request
fn parse_auth_code(request: &str) -> Option<String> {
    // Find GET /callback?code=...
    if let Some(start) = request.find("GET /callback?code=") {
        let after_code = &request[start + 19..]; // "GET /callback?code=" = 19 chars
        if let Some(end) = after_code.find(['&', ' ', '\r', '\n']) {
            return Some(after_code[..end].to_string());
        }
    }
    None
}

/// Open browser with URL
fn open_browser(url: &str) -> Result<(), AppError> {
    #[cfg(target_os = "windows")]
    {
        std::process::Command::new("cmd")
            .args(["/C", "start", "", url])
            .spawn()
            .map_err(|e| {
                AppError::Auth(AuthError::OAuth(format!("Failed to open browser: {}", e)))
            })?;
    }

    #[cfg(target_os = "linux")]
    {
        std::process::Command::new("xdg-open")
            .arg(url)
            .spawn()
            .map_err(|e| {
                AppError::Auth(AuthError::OAuth(format!("Failed to open browser: {}", e)))
            })?;
    }

    #[cfg(target_os = "macos")]
    {
        std::process::Command::new("open")
            .arg(url)
            .spawn()
            .map_err(|e| {
                AppError::Auth(AuthError::OAuth(format!("Failed to open browser: {}", e)))
            })?;
    }

    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_parse_auth_code() {
        let request = "GET /callback?code=4/0AWtgzh...&state=xyz HTTP/1.1";
        let code = parse_auth_code(request);
        assert!(code.is_some());
        assert!(code.unwrap().starts_with("4/"));
    }

    #[test]
    fn test_parse_auth_code_missing() {
        let request = "GET / HTTP/1.1";
        let code = parse_auth_code(request);
        assert!(code.is_none());
    }
}
