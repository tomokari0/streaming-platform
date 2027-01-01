//! Firebase Authentication REST API client

use crate::core::errors::{AppError, AuthError, NetworkError};
use reqwest::{
    header::{HeaderMap, AUTHORIZATION, CONTENT_TYPE},
    Client,
};
use serde::{Deserialize, Serialize};
use std::time::Duration;
use tracing::{debug, error, info};
use url::Url;

/// Firebase Auth REST API client
#[derive(Clone)]
pub struct FirebaseAuthClient {
    client: Client,
    api_key: String,
    project_id: String,
    base_url: Url,
}

impl FirebaseAuthClient {
    pub fn new(api_key: String, project_id: String) -> Result<Self, AppError> {
        if api_key.is_empty() {
            return Err(AppError::Auth(AuthError::InvalidToken));
        }

        let base_url = Url::parse("https://identitytoolkit.googleapis.com/v1/")
            .map_err(|e| AppError::Auth(AuthError::InvalidToken))?;

        let client = Client::builder()
            .timeout(Duration::from_secs(30))
            .build()
            .map_err(|e| {
                AppError::Network(NetworkError::Http {
                    status: 0,
                    message: e.to_string(),
                })
            })?;

        Ok(Self {
            client,
            api_key,
            project_id,
            base_url,
        })
    }

    /// Sign in with email and password
    pub async fn sign_in_email(
        &self,
        email: &str,
        password: &str,
    ) -> Result<SignInResponse, AppError> {
        let url = self
            .base_url
            .join("accounts:signInWithPassword")
            .map_err(|e| AppError::Auth(AuthError::InvalidToken))?;

        let request = SignInRequest {
            email: email.to_string(),
            password: password.to_string(),
            return_secure_token: true,
        };

        self.post_with_api_key(&url, &request).await
    }

    /// Sign up with email and password
    pub async fn sign_up_email(
        &self,
        email: &str,
        password: &str,
    ) -> Result<SignInResponse, AppError> {
        let url = self
            .base_url
            .join("accounts:signUp")
            .map_err(|e| AppError::Auth(AuthError::InvalidToken))?;

        let request = SignInRequest {
            email: email.to_string(),
            password: password.to_string(),
            return_secure_token: true,
        };

        self.post_with_api_key(&url, &request).await
    }

    /// Sign in with Identity Provider (Google, etc.)
    pub async fn sign_in_with_idp(
        &self,
        provider_id: &str,
        id_token: &str,
    ) -> Result<SignInResponse, AppError> {
        let url = self
            .base_url
            .join("accounts:signInWithIdp")
            .map_err(|e| AppError::Auth(AuthError::InvalidToken))?;

        let request = SignInWithIdpRequest {
            request_uri: format!("https://www.googleapis.com/auth/{}", provider_id),
            post_body: format!("id_token={}&providerId={}", id_token, provider_id),
            return_secure_token: true,
            return_idp_credential: true,
        };

        self.post_with_api_key(&url, &request).await
    }

    /// Refresh access token
    pub async fn refresh_token(
        &self,
        refresh_token: &str,
    ) -> Result<RefreshTokenResponse, AppError> {
        let url = self
            .base_url
            .join("accounts:refresh")
            .map_err(|e| AppError::Auth(AuthError::InvalidToken))?;

        let request = RefreshTokenRequest {
            grant_type: "refresh_token".to_string(),
            refresh_token: refresh_token.to_string(),
        };

        self.post_with_api_key(&url, &request).await
    }

    /// Send password reset email
    pub async fn send_password_reset(&self, email: &str) -> Result<(), AppError> {
        let url = self
            .base_url
            .join("accounts:sendOobCode")
            .map_err(|e| AppError::Auth(AuthError::InvalidToken))?;

        let request = PasswordResetRequest {
            request_type: "PASSWORD_RESET".to_string(),
            email: email.to_string(),
        };

        let _response: PasswordResetResponse = self.post_with_api_key(&url, &request).await?;
        Ok(())
    }

    /// Update user profile (display name, photo)
    pub async fn update_profile(&self, id_token: &str, display_name: &str) -> Result<(), AppError> {
        let url = self
            .base_url
            .join("accounts:update")
            .map_err(|e| AppError::Auth(AuthError::InvalidToken))?;

        let request = UpdateProfileRequest {
            id_token: id_token.to_string(),
            display_name: Some(display_name.to_string()),
            photo_url: None,
            delete_attribute: vec![],
            return_secure_token: true,
        };

        let _response: SignInResponse = self.post_with_api_key(&url, &request).await?;
        Ok(())
    }

    /// Verify email
    pub async fn send_email_verification(&self, id_token: &str) -> Result<(), AppError> {
        let url = self
            .base_url
            .join("accounts:sendOobCode")
            .map_err(|e| AppError::Auth(AuthError::InvalidToken))?;

        let request = EmailVerificationRequest {
            request_type: "VERIFY_EMAIL".to_string(),
            id_token: id_token.to_string(),
        };

        let _response: PasswordResetResponse = self.post_with_api_key(&url, &request).await?;
        Ok(())
    }

    /// Delete account
    pub async fn delete_account(&self, id_token: &str) -> Result<(), AppError> {
        let url = self
            .base_url
            .join("accounts:delete")
            .map_err(|e| AppError::Auth(AuthError::InvalidToken))?;

        let request = DeleteAccountRequest {
            id_token: id_token.to_string(),
        };

        let _response: serde_json::Value = self.post_with_api_key(&url, &request).await?;
        Ok(())
    }

    /// Get account info
    pub async fn get_account_info(&self, id_token: &str) -> Result<AccountInfoResponse, AppError> {
        let url = self
            .base_url
            .join("accounts:lookup")
            .map_err(|e| AppError::Auth(AuthError::InvalidToken))?;

        let request = AccountInfoRequest {
            id_token: vec![id_token.to_string()],
        };

        self.post_with_api_key(&url, &request).await
    }

    // Internal: POST with API key
    async fn post_with_api_key<T: Serialize, R: for<'de> Deserialize<'de>>(
        &self,
        url: &Url,
        request: &T,
    ) -> Result<R, AppError> {
        let mut url = url.clone();
        url.query_pairs_mut().append_pair("key", &self.api_key);

        let response = self
            .client
            .post(url)
            .header(CONTENT_TYPE, "application/json")
            .json(request)
            .send()
            .await
            .map_err(|e| {
                error!("Firebase Auth request failed: {}", e);
                AppError::from(e)
            })?;

        let status = response.status();
        let body = response.text().await.map_err(|e| AppError::from(e))?;

        debug!("Firebase Auth response: {} - {}", status, body);

        if status.is_success() {
            serde_json::from_str(&body).map_err(|e| AppError::from(e))
        } else {
            let error: FirebaseError =
                serde_json::from_str(&body).unwrap_or_else(|_| FirebaseError {
                    error: FirebaseErrorDetail {
                        code: status.as_u16(),
                        message: body,
                        errors: vec![],
                    },
                });
            error!(
                "Firebase Auth error: {} - {}",
                error.error.code, error.error.message
            );
            Err(AppError::Auth(AuthError::FirebaseApi {
                code: error.error.code.to_string(),
                message: error.error.message,
            }))
        }
    }
}

// Request/Response types

#[derive(Serialize)]
struct SignInRequest {
    email: String,
    password: String,
    return_secure_token: bool,
}

#[derive(Deserialize)]
pub struct SignInResponse {
    #[serde(rename = "localId")]
    pub local_id: String,
    pub email: String,
    #[serde(rename = "displayName")]
    pub display_name: Option<String>,
    #[serde(rename = "photoUrl")]
    pub photo_url: Option<String>,
    #[serde(rename = "idToken")]
    pub id_token: String,
    #[serde(rename = "refreshToken")]
    pub refresh_token: String,
    #[serde(rename = "expiresIn")]
    pub expires_in: u64,
    #[serde(rename = "registered")]
    pub registered: bool,
}

#[derive(Serialize)]
struct SignInWithIdpRequest {
    request_uri: String,
    post_body: String,
    return_secure_token: bool,
    return_idp_credential: bool,
}

#[derive(Serialize)]
struct RefreshTokenRequest {
    grant_type: String,
    refresh_token: String,
}

#[derive(Deserialize)]
pub struct RefreshTokenResponse {
    #[serde(rename = "access_token")]
    pub access_token: String,
    #[serde(rename = "id_token")]
    pub id_token: String,
    #[serde(rename = "refresh_token")]
    pub refresh_token: String,
    #[serde(rename = "expires_in")]
    pub expires_in: u64,
    #[serde(rename = "token_type")]
    pub token_type: String,
}

#[derive(Serialize)]
struct PasswordResetRequest {
    request_type: String,
    email: String,
}

#[derive(Deserialize)]
struct PasswordResetResponse {
    #[serde(rename = "email")]
    pub email: String,
}

#[derive(Serialize)]
struct UpdateProfileRequest {
    id_token: String,
    #[serde(rename = "displayName")]
    display_name: Option<String>,
    #[serde(rename = "photoUrl")]
    photo_url: Option<String>,
    #[serde(rename = "deleteAttribute")]
    delete_attribute: Vec<String>,
    #[serde(rename = "returnSecureToken")]
    return_secure_token: bool,
}

#[derive(Serialize)]
struct EmailVerificationRequest {
    request_type: String,
    id_token: String,
}

#[derive(Serialize)]
struct DeleteAccountRequest {
    id_token: String,
}

#[derive(Serialize)]
struct AccountInfoRequest {
    id_token: Vec<String>,
}

#[derive(Deserialize)]
pub struct AccountInfoResponse {
    pub users: Vec<UserInfo>,
}

#[derive(Deserialize)]
pub struct UserInfo {
    #[serde(rename = "localId")]
    pub local_id: String,
    pub email: String,
    #[serde(rename = "emailVerified")]
    pub email_verified: bool,
    #[serde(rename = "displayName")]
    pub display_name: Option<String>,
    #[serde(rename = "photoUrl")]
    pub photo_url: Option<String>,
    #[serde(rename = "passwordHash")]
    pub password_hash: Option<String>,
    #[serde(rename = "providerUserInfo")]
    pub provider_user_info: Vec<ProviderUserInfo>,
    #[serde(rename = "validSince")]
    pub valid_since: String,
    #[serde(rename = "lastLoginAt")]
    pub last_login_at: String,
    #[serde(rename = "createdAt")]
    pub created_at: String,
}

#[derive(Deserialize)]
pub struct ProviderUserInfo {
    #[serde(rename = "providerId")]
    pub provider_id: String,
    #[serde(rename = "federatedId")]
    pub federated_id: String,
    #[serde(rename = "email")]
    pub email: String,
    #[serde(rename = "displayName")]
    pub display_name: Option<String>,
    #[serde(rename = "photoUrl")]
    pub photo_url: Option<String>,
    #[serde(rename = "rawId")]
    pub raw_id: String,
}

#[derive(Deserialize)]
struct FirebaseError {
    error: FirebaseErrorDetail,
}

#[derive(Deserialize)]
struct FirebaseErrorDetail {
    code: u16,
    message: String,
    errors: Vec<FirebaseErrorItem>,
}

#[derive(Deserialize)]
struct FirebaseErrorItem {
    message: String,
    domain: String,
    reason: String,
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_sign_in_response_deserialization() {
        let json = r#"{
            "localId": "user123",
            "email": "test@example.com",
            "idToken": "abc123",
            "refreshToken": "refresh123",
            "expiresIn": "3600",
            "registered": true
        }"#;

        let response: SignInResponse = serde_json::from_str(json).unwrap();
        assert_eq!(response.local_id, "user123");
        assert_eq!(response.email, "test@example.com");
        assert_eq!(response.id_token, "abc123");
        assert_eq!(response.refresh_token, "refresh123");
        assert_eq!(response.expires_in, 3600);
        assert!(response.registered);
    }
}
