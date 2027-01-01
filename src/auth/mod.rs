//! Authentication module - Firebase Authentication via REST API

pub mod email_password;
pub mod firebase_rest;
pub mod google_oauth;
pub mod session;
pub mod token_manager;

use crate::core::errors::{AppError, AuthError};
use crate::core::{AppResult, AppState};
use crate::models::User;

use std::sync::Arc;
use tokio::sync::RwLock;

/// Authentication service
pub struct AuthService {
    state: &'static AppState,
    firebase_client: Arc<firebase_rest::FirebaseAuthClient>,
    token_manager: Arc<RwLock<token_manager::TokenManager>>,
    google_oauth: Arc<google_oauth::GoogleOAuth>,
}

impl AuthService {
    pub fn new(
        state: &'static AppState,
        config: &crate::core::config::AppConfig,
    ) -> AppResult<Self> {
        let firebase_client = Arc::new(firebase_rest::FirebaseAuthClient::new(
            config.firebase.api_key.clone(),
            config.firebase.project_id.clone(),
        )?);

        let token_manager = Arc::new(RwLock::new(token_manager::TokenManager::new()));

        let google_oauth = if let (Some(client_id), Some(client_secret)) = (
            &config.firebase.google_client_id,
            &config.firebase.google_client_secret,
        ) {
            Arc::new(google_oauth::GoogleOAuth::new(
                client_id.clone(),
                client_secret.clone(),
                config.firebase.auth_domain.clone(),
            )?)
        } else {
            Arc::new(google_oauth::GoogleOAuth::disabled())
        };

        Ok(Self {
            state,
            firebase_client,
            token_manager,
            google_oauth,
        })
    }

    /// Sign in with email and password
    pub async fn sign_in_email(&self, email: &str, password: &str) -> AppResult<UserSession> {
        let response = self.firebase_client.sign_in_email(email, password).await?;

        let session = UserSession {
            uid: response.local_id,
            email: response.email,
            display_name: response.display_name.unwrap_or_default(),
            photo_url: None,
            access_token: response.id_token,
            refresh_token: response.refresh_token,
            id_token: response.id_token,
            expires_at: chrono::Utc::now().timestamp() + response.expires_in as i64,
            is_anonymous: false,
        };

        // Store tokens securely
        self.token_manager
            .write()
            .await
            .store_tokens(&session)
            .await?;

        Ok(session)
    }

    /// Sign up with email and password
    pub async fn sign_up_email(
        &self,
        email: &str,
        password: &str,
        display_name: &str,
    ) -> AppResult<UserSession> {
        let response = self.firebase_client.sign_up_email(email, password).await?;

        // Update profile with display name
        if !display_name.is_empty() {
            self.firebase_client
                .update_profile(&response.id_token, display_name)
                .await?;
        }

        let session = UserSession {
            uid: response.local_id,
            email: response.email,
            display_name: display_name.to_string(),
            photo_url: None,
            access_token: response.id_token.clone(),
            refresh_token: response.refresh_token,
            id_token: response.id_token,
            expires_at: chrono::Utc::now().timestamp() + response.expires_in as i64,
            is_anonymous: false,
        };

        self.token_manager
            .write()
            .await
            .store_tokens(&session)
            .await?;

        Ok(session)
    }

    /// Sign in with Google OAuth
    pub async fn sign_in_google(&self) -> AppResult<UserSession> {
        if self.google_oauth.is_disabled() {
            return Err(AppError::Auth(AuthError::GoogleSignInFailed(
                "Google OAuth not configured".to_string(),
            )));
        }

        // Start OAuth flow
        let auth_url = self.google_oauth.get_auth_url();

        // Open browser and wait for callback
        let auth_code = self.google_oauth.wait_for_callback().await?;

        // Exchange code for tokens
        let token_response = self.google_oauth.exchange_code(&auth_code).await?;

        // Sign in with Firebase using Google ID token
        let response = self
            .firebase_client
            .sign_in_with_idp("google.com", &token_response.id_token)
            .await?;

        let session = UserSession {
            uid: response.local_id,
            email: response.email,
            display_name: response.display_name.unwrap_or_default(),
            photo_url: response.photo_url,
            access_token: response.id_token.clone(),
            refresh_token: response.refresh_token,
            id_token: response.id_token,
            expires_at: chrono::Utc::now().timestamp() + response.expires_in as i64,
            is_anonymous: false,
        };

        self.token_manager
            .write()
            .await
            .store_tokens(&session)
            .await?;

        Ok(session)
    }

    /// Send password reset email
    pub async fn send_password_reset(&self, email: &str) -> AppResult<()> {
        self.firebase_client.send_password_reset(email).await
    }

    /// Refresh access token
    pub async fn refresh_token(&self) -> AppResult<()> {
        let refresh_token = {
            let manager = self.token_manager.read().await;
            manager.get_refresh_token().await?
        };

        let response = self.firebase_client.refresh_token(&refresh_token).await?;

        let mut manager = self.token_manager.write().await;
        manager
            .update_tokens(
                response.access_token,
                response.id_token,
                response.expires_in as i64,
            )
            .await?;

        // Update state
        self.state.update_tokens(
            response.access_token,
            response.id_token,
            response.expires_in as i64,
        );

        Ok(())
    }

    /// Sign out
    pub async fn sign_out(&self) -> AppResult<()> {
        self.token_manager.write().await.clear_tokens().await?;
        self.state.clear_user_session();
        Ok(())
    }

    /// Get current user session
    pub async fn current_session(&self) -> Option<crate::core::state::UserSession> {
        self.state.user_session()
    }

    /// Check if authenticated
    pub fn is_authenticated(&self) -> bool {
        self.state.is_authenticated()
    }

    /// Get valid access token (refresh if needed)
    pub async fn get_access_token(&self) -> AppResult<Option<String>> {
        let manager = self.token_manager.read().await;
        manager.get_valid_access_token().await
    }
}

/// User session (re-export from state)
pub use crate::core::state::UserSession;
