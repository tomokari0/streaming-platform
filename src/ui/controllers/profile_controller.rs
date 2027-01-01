//! Profile Controller - Handles user profile screen logic

use crate::auth::AuthService;
use crate::core::{AppResult, AppState};
use crate::database::DatabaseService;
use crate::models::User;
use crate::ui::toast_controller::ToastController;
use std::sync::Arc;
use tracing::{debug, info, warn};

pub struct ProfileController {
    state: &'static AppState,
    auth_service: Arc<AuthService>,
    database_service: Arc<DatabaseService>,
    toast: Arc<ToastController>,
}

impl ProfileController {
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
        info!("Setting up profile controller callbacks");
        Ok(())
    }

    /// Get current user profile
    pub fn get_user(&self) -> Option<User> {
        self.state.current_user()
    }

    /// Update user profile
    pub async fn update_profile(
        &self,
        display_name: String,
        photo_url: Option<String>,
    ) -> AppResult<()> {
        debug!(
            "Updating profile: name={}, photo={:?}",
            display_name, photo_url
        );

        if display_name.trim().is_empty() {
            self.toast
                .show("El nombre no puede estar vacío", "error")
                .await;
            return Ok(());
        }

        if display_name.len() > 50 {
            self.toast
                .show("El nombre es demasiado largo (máx. 50 caracteres)", "error")
                .await;
            return Ok(());
        }

        self.state.set_loading(true);

        // Update in Firebase Auth
        if let Some(session) = self.auth_service.current_session().await {
            if let Err(e) = self
                .auth_service
                .update_profile(&session.access_token, &display_name)
                .await
            {
                error!("Failed to update Firebase profile: {}", e);
                self.toast.show("Error al actualizar perfil", "error").await;
                self.state.set_loading(false);
                return Ok(());
            }
        }

        // Update local session
        if let Some(mut session) = self.state.user_session() {
            session.display_name = display_name.clone();
            if let Some(photo) = photo_url.clone() {
                session.photo_url = Some(photo);
            }
            self.state.set_user_session(session);
        }

        // Update in Firestore
        if let Some(session) = self.auth_service.current_session().await {
            if let Err(e) = self
                .database_service
                .users()
                .update_profile(
                    &session.access_token,
                    &session.uid,
                    Some(display_name.clone()),
                    photo_url.clone(),
                )
                .await
            {
                warn!("Failed to update Firestore profile: {}", e);
            }
        }

        self.state.set_loading(false);
        self.toast
            .show("Perfil actualizado correctamente", "success")
            .await;

        Ok(())
    }

    /// Change password
    pub async fn change_password(
        &self,
        current_password: String,
        new_password: String,
    ) -> AppResult<()> {
        debug!("Changing password");

        if new_password.len() < 8 {
            self.toast
                .show(
                    "La nueva contraseña debe tener al menos 8 caracteres",
                    "error",
                )
                .await;
            return Ok(());
        }

        self.state.set_loading(true);

        // Firebase requires re-authentication for password change
        // This would be implemented using Firebase's reauthenticate flow
        // For now, show info message
        self.toast
            .show(
                "La función de cambio de contraseña requiere re-autenticación. Próximamente.",
                "info",
            )
            .await;

        self.state.set_loading(false);
        Ok(())
    }

    /// Sign out
    pub async fn sign_out(&self) -> AppResult<()> {
        info!("Signing out user");

        if let Err(e) = self.auth_service.sign_out().await {
            warn!("Error during sign out: {}", e);
        }

        self.state.clear_user_session();
        self.toast
            .show("Sesión cerrada correctamente", "info")
            .await;

        Ok(())
    }

    /// Delete account
    pub async fn delete_account(&self) -> AppResult<()> {
        info!("Deleting account");

        // This is a dangerous operation - would require confirmation
        self.toast
            .show(
                "La eliminación de cuenta requiere confirmación adicional. Próximamente.",
                "warning",
            )
            .await;

        Ok(())
    }
}
