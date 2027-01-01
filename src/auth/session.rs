//! Session management and persistence

use crate::auth::token_manager::TokenManager;
use crate::core::errors::AppError;
use crate::core::state::UserSession;
use crate::core::{AppResult, AppState};
use tracing::{debug, info};

/// Session manager for handling user sessions
pub struct SessionManager {
    state: &'static AppState,
    token_manager: TokenManager,
}

impl SessionManager {
    pub fn new(state: &'static AppState) -> Self {
        Self {
            state,
            token_manager: TokenManager::new(),
        }
    }

    /// Initialize session from stored tokens
    pub async fn initialize(&self) -> AppResult<()> {
        info!("Initializing session...");

        if let Some(session) = self.token_manager.load_tokens().await? {
            if !session.is_expired() {
                info!("Restored session for: {}", session.email);
                self.state.set_user_session(session);
            } else {
                debug!("Stored session expired, clearing");
                self.token_manager.clear_tokens().await?;
            }
        } else {
            debug!("No stored session found");
        }

        Ok(())
    }

    /// Create new session
    pub fn create_session(&self, session: UserSession) {
        info!("Creating new session for: {}", session.email);
        self.state.set_user_session(session);
    }

    /// Update session tokens
    pub fn update_tokens(&self, access_token: String, id_token: String, expires_in: i64) {
        self.state.update_tokens(access_token, id_token, expires_in);
    }

    /// Get current session
    pub fn current_session(&self) -> Option<UserSession> {
        self.state.user_session()
    }

    /// Check if authenticated
    pub fn is_authenticated(&self) -> bool {
        self.state.is_authenticated()
    }

    /// End session
    pub async fn end_session(&self) -> AppResult<()> {
        info!("Ending session");
        self.token_manager.clear_tokens().await?;
        self.state.clear_user_session();
        Ok(())
    }

    /// Refresh session if needed
    pub async fn ensure_valid_session(&self) -> AppResult<bool> {
        if let Some(session) = self.current_session() {
            if session.is_expired() {
                debug!("Session expired, needs refresh");
                return Ok(false);
            }
            return Ok(true);
        }
        Ok(false)
    }
}
