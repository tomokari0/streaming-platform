//! Secure token management using system keyring

use crate::core::errors::{AppError, StorageError};
use crate::core::state::UserSession;
use keyring::Entry;
use serde::{Deserialize, Serialize};
use std::time::{SystemTime, UNIX_EPOCH};
use tracing::{debug, warn};

const KEYRING_SERVICE: &str = "streaming-platform";
const KEYRING_ACCOUNT: &str = "user-session";

/// Stored token data
#[derive(Debug, Clone, Serialize, Deserialize)]
struct StoredTokens {
    access_token: String,
    refresh_token: String,
    id_token: String,
    expires_at: u64, // Unix timestamp
    uid: String,
    email: String,
    display_name: String,
    photo_url: Option<String>,
}

impl From<UserSession> for StoredTokens {
    fn from(session: UserSession) -> Self {
        Self {
            access_token: session.access_token,
            refresh_token: session.refresh_token,
            id_token: session.id_token,
            expires_at: session.expires_at as u64,
            uid: session.uid,
            email: session.email,
            display_name: session.display_name,
            photo_url: session.photo_url,
        }
    }
}

impl From<StoredTokens> for UserSession {
    fn from(tokens: StoredTokens) -> Self {
        Self {
            uid: tokens.uid,
            email: tokens.email,
            display_name: tokens.display_name,
            photo_url: tokens.photo_url,
            access_token: tokens.access_token,
            refresh_token: tokens.refresh_token,
            id_token: tokens.id_token,
            expires_at: tokens.expires_at as i64,
            is_anonymous: false,
        }
    }
}

/// Token manager for secure storage and automatic refresh
pub struct TokenManager {
    entry: Entry,
}

impl TokenManager {
    pub fn new() -> Self {
        let entry =
            Entry::new(KEYRING_SERVICE, KEYRING_ACCOUNT).expect("Failed to create keyring entry");
        Self { entry }
    }

    /// Store tokens securely in system keyring
    pub async fn store_tokens(&self, session: &UserSession) -> Result<(), AppError> {
        let stored = StoredTokens::from(session.clone());
        let json = serde_json::to_string(&stored)
            .map_err(|e| AppError::Storage(StorageError::Serialization(e.to_string())))?;

        self.entry
            .set_password(&json)
            .map_err(|e| AppError::Storage(StorageError::from(e)))?;

        debug!("Tokens stored securely for user: {}", session.email);
        Ok(())
    }

    /// Load tokens from keyring
    pub async fn load_tokens(&self) -> Result<Option<UserSession>, AppError> {
        match self.entry.get_password() {
            Ok(json) => {
                let stored: StoredTokens = serde_json::from_str(&json)
                    .map_err(|e| AppError::Storage(StorageError::Serialization(e.to_string())))?;

                debug!("Tokens loaded for user: {}", stored.email);
                Ok(Some(stored.into()))
            }
            Err(keyring::Error::NoEntry) => {
                debug!("No stored tokens found");
                Ok(None)
            }
            Err(e) => {
                warn!("Failed to load tokens: {}", e);
                Err(AppError::Storage(StorageError::from(e)))
            }
        }
    }

    /// Clear stored tokens
    pub async fn clear_tokens(&self) -> Result<(), AppError> {
        self.entry
            .delete_credential()
            .map_err(|e| AppError::Storage(StorageError::from(e)))?;
        debug!("Tokens cleared from keyring");
        Ok(())
    }

    /// Get valid access token (refresh if expired)
    pub async fn get_valid_access_token(&self) -> Result<Option<String>, AppError> {
        let session = self.load_tokens().await?;

        if let Some(mut session) = session {
            if session.is_expired() {
                debug!("Access token expired, needs refresh");
                // Token refresh is handled by AuthService
                // Return None to indicate refresh needed
                return Ok(None);
            }
            Ok(Some(session.access_token))
        } else {
            Ok(None)
        }
    }

    /// Get refresh token
    pub async fn get_refresh_token(&self) -> Result<Option<String>, AppError> {
        let session = self.load_tokens().await?;
        Ok(session.map(|s| s.refresh_token))
    }

    /// Update tokens after refresh
    pub async fn update_tokens(
        &self,
        access_token: String,
        id_token: String,
        expires_in: i64,
    ) -> Result<(), AppError> {
        let mut session = self
            .load_tokens()
            .await?
            .ok_or_else(|| AppError::Auth(crate::core::errors::AuthError::SessionExpired))?;

        session.access_token = access_token;
        session.id_token = id_token;
        session.expires_at = current_timestamp() + expires_in;

        self.store_tokens(&session).await
    }

    /// Check if tokens exist and are valid
    pub async fn has_valid_session(&self) -> bool {
        self.load_tokens()
            .await
            .map(|s| s.map(|s| !s.is_expired()).unwrap_or(false))
            .unwrap_or(false)
    }

    /// Get stored user info without tokens
    pub async fn get_user_info(
        &self,
    ) -> Result<Option<(String, String, String, Option<String>)>, AppError> {
        let session = self.load_tokens().await?;
        Ok(session.map(|s| (s.uid, s.email, s.display_name, s.photo_url)))
    }
}

impl Default for TokenManager {
    fn default() -> Self {
        Self::new()
    }
}

fn current_timestamp() -> u64 {
    SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .unwrap_or_default()
        .as_secs()
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::core::state::UserSession;

    #[tokio::test]
    async fn test_token_manager() {
        let manager = TokenManager::new();

        // Clear any existing tokens
        manager.clear_tokens().await.ok();

        // Store tokens
        let session = UserSession {
            uid: "test-user".to_string(),
            email: "test@example.com".to_string(),
            display_name: "Test User".to_string(),
            photo_url: None,
            access_token: "access-token".to_string(),
            refresh_token: "refresh-token".to_string(),
            id_token: "id-token".to_string(),
            expires_at: (chrono::Utc::now() + chrono::Duration::hours(1)).timestamp(),
            is_anonymous: false,
        };

        manager.store_tokens(&session).await.unwrap();

        // Load tokens
        let loaded = manager.load_tokens().await.unwrap();
        assert!(loaded.is_some());
        assert_eq!(loaded.unwrap().email, "test@example.com");

        // Clear tokens
        manager.clear_tokens().await.unwrap();
        let loaded = manager.load_tokens().await.unwrap();
        assert!(loaded.is_none());
    }
}
