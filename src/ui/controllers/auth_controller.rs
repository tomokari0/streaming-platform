//! Authentication Controller - Handles login, register, password reset

use crate::auth::AuthService;
use crate::core::{AppResult, AppState};
use crate::database::DatabaseService;
use crate::ui::toast_controller::ToastController;
use std::sync::Arc;
use tracing::{debug, error, info, warn};

pub struct AuthController {
    state: &'static AppState,
    auth_service: Arc<AuthService>,
    database_service: Arc<DatabaseService>,
    toast: Arc<ToastController>,
}

impl AuthController {
    pub fn new(
        state: &'static AppState,
        auth_service: Arc<AuthService>,
        database_service: Arc<DatabaseService>,
    ) -> Self {
        Self {
            state,
            auth_service,
            database_service,
            toast: Arc::new(ToastController::new(state)),
        }
    }

    pub async fn setup_callbacks(&self) -> AppResult<()> {
        info!("Setting up auth controller callbacks");
        Ok(())
    }

    /// Handle email/password login
    pub async fn login_email(
        &self,
        email: String,
        password: String,
        remember: bool,
    ) -> AppResult<()> {
        debug!("Login attempt for: {}", email);

        if email.is_empty() || password.is_empty() {
            self.toast
                .show("Por favor completa todos los campos", "error")
                .await;
            return Ok(());
        }

        if !email.contains('@') {
            self.toast.show("Formato de correo inválido", "error").await;
            return Ok(());
        }

        self.state.set_loading(true);
        self.state.set_error(None);

        match self.auth_service.sign_in_email(&email, &password).await {
            Ok(session) => {
                info!("Login successful for: {}", session.email);
                self.state.set_user_session(session);

                // Update last login in Firestore
                if let Err(e) = self
                    .database_service
                    .users()
                    .update_last_login(
                        self.auth_service
                            .current_session()
                            .await
                            .as_ref()
                            .map(|s| &s.access_token)
                            .unwrap_or(""),
                        &self.state.user_session().as_ref().unwrap().uid,
                    )
                    .await
                {
                    warn!("Failed to update last login: {}", e);
                }

                self.state.set_loading(false);
                self.toast.show("¡Bienvenido!", "success").await;

                // Navigate to home - this would be handled by navigation controller
                // The UI will react to state change
            }
            Err(e) => {
                error!("Login failed: {}", e);
                self.state.set_loading(false);

                let error_msg = match e {
                    crate::core::errors::AppError::Auth(
                        crate::core::errors::AuthError::InvalidCredentials,
                    ) => "Credenciales inválidas. Verifica tu correo y contraseña.",
                    crate::core::errors::AppError::Auth(
                        crate::core::errors::AuthError::EmailVerificationRequired,
                    ) => "Por favor verifica tu correo electrónico antes de iniciar sesión.",
                    crate::core::errors::AppError::Auth(
                        crate::core::errors::AuthError::TooManyRequests,
                    ) => "Demasiados intentos. Intenta de nuevo más tarde.",
                    crate::core::errors::AppError::Auth(
                        crate::core::errors::AuthError::FirebaseApi { message, .. },
                    ) => &message,
                    crate::core::errors::AppError::Network(
                        crate::core::errors::NetworkError::Offline,
                    ) => "Sin conexión a internet. Verifica tu conexión.",
                    _ => "Error al iniciar sesión. Inténtalo de nuevo.",
                };

                self.state.set_error(Some(error_msg.to_string()));
                self.toast.show(error_msg, "error").await;
            }
        }

        Ok(())
    }

    /// Handle Google OAuth login
    pub async fn login_google(&self) -> AppResult<()> {
        info!("Starting Google OAuth flow");

        self.state.set_loading(true);
        self.state.set_error(None);

        match self.auth_service.sign_in_google().await {
            Ok(session) => {
                info!("Google login successful for: {}", session.email);
                self.state.set_user_session(session);
                self.state.set_loading(false);
                self.toast.show("¡Bienvenido!", "success").await;
            }
            Err(e) => {
                error!("Google login failed: {}", e);
                self.state.set_loading(false);

                let error_msg = if e.to_string().contains("not configured") {
                    "Google Sign-In no está configurado. Contacta al administrador."
                } else if e.to_string().contains("Timeout") {
                    "Tiempo de espera agotado. Intenta de nuevo."
                } else if e.to_string().contains("cancel") || e.to_string().contains("Cancelled") {
                    "Inicio de sesión cancelado."
                } else {
                    "Error al iniciar sesión con Google. Inténtalo de nuevo."
                };

                self.state.set_error(Some(error_msg.to_string()));
                self.toast.show(error_msg, "error").await;
            }
        }

        Ok(())
    }

    /// Handle registration
    pub async fn register(
        &self,
        email: String,
        password: String,
        display_name: String,
        terms_accepted: bool,
    ) -> AppResult<()> {
        debug!("Registration attempt for: {} ({})", display_name, email);

        if !terms_accepted {
            self.toast
                .show("Debes aceptar los términos y condiciones", "error")
                .await;
            return Ok(());
        }

        if display_name.trim().is_empty() {
            self.toast
                .show("Por favor ingresa tu nombre", "error")
                .await;
            return Ok(());
        }

        if email.is_empty() || password.is_empty() {
            self.toast
                .show("Por favor completa todos los campos", "error")
                .await;
            return Ok(());
        }

        if password.len() < 8 {
            self.toast
                .show("La contraseña debe tener al menos 8 caracteres", "error")
                .await;
            return Ok(());
        }

        if !email.contains('@') {
            self.toast.show("Formato de correo inválido", "error").await;
            return Ok(());
        }

        if password != password { // This would be confirm_password in real implementation
             // Note: confirm_password would be passed separately
        }

        self.state.set_loading(true);
        self.state.set_error(None);

        match self
            .auth_service
            .sign_up_email(&email, &password, &display_name)
            .await
        {
            Ok(session) => {
                info!("Registration successful for: {}", session.email);
                self.state.set_user_session(session);

                // Create user document in Firestore
                if let Err(e) = self
                    .database_service
                    .users()
                    .upsert_user(
                        self.auth_service
                            .current_session()
                            .await
                            .as_ref()
                            .map(|s| &s.access_token)
                            .unwrap_or(""),
                        &crate::models::User::new(
                            session.uid.clone(),
                            session.email.clone(),
                            session.display_name.clone(),
                        ),
                    )
                    .await
                {
                    warn!("Failed to create user document: {}", e);
                }

                self.state.set_loading(false);
                self.toast
                    .show("¡Cuenta creada exitosamente!", "success")
                    .await;
            }
            Err(e) => {
                error!("Registration failed: {}", e);
                self.state.set_loading(false);

                let error_msg = match e {
                    crate::core::errors::AppError::Auth(
                        crate::core::errors::AuthError::EmailAlreadyInUse,
                    ) => "Este correo ya está registrado. Intenta iniciar sesión.",
                    crate::core::errors::AppError::Auth(
                        crate::core::errors::AuthError::WeakPassword,
                    ) => "La contraseña es demasiado débil. Usa al menos 8 caracteres.",
                    crate::core::errors::AppError::Auth(
                        crate::core::errors::AuthError::InvalidEmail,
                    ) => "Formato de correo inválido.",
                    crate::core::errors::AppError::Auth(
                        crate::core::errors::AuthError::TooManyRequests,
                    ) => "Demasiados intentos. Intenta de nuevo más tarde.",
                    crate::core::errors::AppError::Auth(
                        crate::core::errors::AuthError::FirebaseApi { message, .. },
                    ) => &message,
                    _ => "Error al crear la cuenta. Inténtalo de nuevo.",
                };

                self.state.set_error(Some(error_msg.to_string()));
                self.toast.show(error_msg, "error").await;
            }
        }

        Ok(())
    }

    /// Handle password reset
    pub async fn reset_password(&self, email: String) -> AppResult<()> {
        debug!("Password reset request for: {}", email);

        if email.is_empty() || !email.contains('@') {
            self.toast.show("Ingresa un correo válido", "error").await;
            return Ok(());
        }

        self.state.set_loading(true);
        self.state.set_error(None);

        match self.auth_service.send_password_reset(&email).await {
            Ok(_) => {
                info!("Password reset email sent to: {}", email);
                self.state.set_loading(false);
                // The UI handles showing the "email sent" state
                self.toast
                    .show(
                        "Si el correo existe, recibirás un enlace de recuperación",
                        "info",
                    )
                    .await;
            }
            Err(e) => {
                error!("Password reset failed: {}", e);
                self.state.set_loading(false);

                let error_msg = "Error al enviar el correo de recuperación. Inténtalo de nuevo.";
                self.state.set_error(Some(error_msg.to_string()));
                self.toast.show(error_msg, "error").await;
            }
        }

        Ok(())
    }

    /// Handle logout
    pub async fn logout(&self) -> AppResult<()> {
        info!("Logging out user");

        if let Err(e) = self.auth_service.sign_out().await {
            warn!("Error during logout: {}", e);
        }

        self.state.clear_user_session();
        self.toast
            .show("Sesión cerrada correctamente", "info")
            .await;

        Ok(())
    }

    /// Check if user is authenticated
    pub fn is_authenticated(&self) -> bool {
        self.state.is_authenticated()
    }
}
