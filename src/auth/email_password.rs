//! Email/Password authentication flows

use crate::auth::firebase_rest::FirebaseAuthClient;
use crate::core::errors::{AppError, AuthError};

/// Email/Password authentication handler
pub struct EmailPasswordAuth {
    firebase_client: FirebaseAuthClient,
}

impl EmailPasswordAuth {
    pub fn new(firebase_client: FirebaseAuthClient) -> Self {
        Self { firebase_client }
    }

    /// Sign in with email and password
    pub async fn sign_in(
        &self,
        email: &str,
        password: &str,
    ) -> Result<EmailAuthResponse, AppError> {
        validate_email(email)?;
        validate_password(password)?;

        let response = self.firebase_client.sign_in_email(email, password).await?;

        Ok(EmailAuthResponse {
            uid: response.local_id,
            email: response.email,
            display_name: response.display_name,
            photo_url: response.photo_url,
            id_token: response.id_token,
            refresh_token: response.refresh_token,
            expires_in: response.expires_in,
        })
    }

    /// Sign up with email and password
    pub async fn sign_up(
        &self,
        email: &str,
        password: &str,
        display_name: &str,
    ) -> Result<EmailAuthResponse, AppError> {
        validate_email(email)?;
        validate_password(password)?;
        validate_display_name(display_name)?;

        let response = self.firebase_client.sign_up_email(email, password).await?;

        // Update profile with display name
        if !display_name.is_empty() {
            self.firebase_client
                .update_profile(&response.id_token, display_name)
                .await?;
        }

        Ok(EmailAuthResponse {
            uid: response.local_id,
            email: response.email,
            display_name: Some(display_name.to_string()),
            photo_url: response.photo_url,
            id_token: response.id_token,
            refresh_token: response.refresh_token,
            expires_in: response.expires_in,
        })
    }

    /// Send password reset email
    pub async fn send_password_reset(&self, email: &str) -> Result<(), AppError> {
        validate_email(email)?;
        self.firebase_client.send_password_reset(email).await
    }

    /// Send email verification
    pub async fn send_email_verification(&self, id_token: &str) -> Result<(), AppError> {
        self.firebase_client.send_email_verification(id_token).await
    }

    /// Change password
    pub async fn change_password(
        &self,
        id_token: &str,
        new_password: &str,
    ) -> Result<(), AppError> {
        validate_password(new_password)?;

        // Firebase REST API doesn't have direct password change
        // Would need to use admin SDK or re-authenticate
        // For now, return not implemented
        Err(AppError::Auth(AuthError::NotImplemented(
            "Password change requires re-authentication".to_string(),
        )))
    }

    /// Delete account
    pub async fn delete_account(&self, id_token: &str) -> Result<(), AppError> {
        self.firebase_client.delete_account(id_token).await
    }
}

/// Email auth response
#[derive(Debug, Clone)]
pub struct EmailAuthResponse {
    pub uid: String,
    pub email: String,
    pub display_name: Option<String>,
    pub photo_url: Option<String>,
    pub id_token: String,
    pub refresh_token: String,
    pub expires_in: u64,
}

/// Validate email format
fn validate_email(email: &str) -> Result<(), AppError> {
    if email.is_empty() {
        return Err(AppError::Auth(AuthError::InvalidEmail));
    }

    // Basic email validation
    if !email.contains('@') || !email.contains('.') {
        return Err(AppError::Auth(AuthError::InvalidEmail));
    }

    Ok(())
}

/// Validate password strength
fn validate_password(password: &str) -> Result<(), AppError> {
    if password.len() < 6 {
        return Err(AppError::Auth(AuthError::WeakPassword));
    }
    Ok(())
}

/// Validate display name
fn validate_display_name(name: &str) -> Result<(), AppError> {
    if name.trim().is_empty() {
        return Err(AppError::Auth(AuthError::InvalidToken));
    }
    if name.len() > 50 {
        return Err(AppError::Auth(AuthError::InvalidToken));
    }
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_validate_email() {
        assert!(validate_email("test@example.com").is_ok());
        assert!(validate_email("invalid").is_err());
        assert!(validate_email("").is_err());
        assert!(validate_email("@example.com").is_err());
    }

    #[test]
    fn test_validate_password() {
        assert!(validate_password("password123").is_ok());
        assert!(validate_password("12345").is_err());
        assert!(validate_password("").is_err());
    }

    #[test]
    fn test_validate_display_name() {
        assert!(validate_display_name("John Doe").is_ok());
        assert!(validate_display_name("").is_err());
        assert!(validate_display_name("   ").is_err());
    }
}
