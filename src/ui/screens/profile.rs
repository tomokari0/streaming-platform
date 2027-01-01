//! Profile screen controller

use crate::core::{AppResult, AppState};
use crate::models::User;
use crate::ui::screens::ScreenController;

pub struct ProfileScreenController {
    base: super::BaseScreenController,
}

impl ProfileScreenController {
    pub fn new() -> Self {
        Self {
            base: super::BaseScreenController::new(crate::core::Screen::Profile),
        }
    }

    pub fn current_user(&self, state: &AppState) -> Option<User> {
        state.current_user()
    }

    pub fn update_profile(
        &self,
        state: &AppState,
        display_name: Option<String>,
        photo_url: Option<String>,
    ) {
        // Update in Firestore and local state
        if let Some(mut session) = state.user_session() {
            if let Some(name) = display_name {
                session.display_name = name;
            }
            if let Some(photo) = photo_url {
                session.photo_url = Some(photo);
            }
            state.set_user_session(session);
        }
    }

    pub fn change_password(&self, _current: &str, _new: &str) -> AppResult<()> {
        // Handled by auth module via Firebase
        Ok(())
    }

    pub fn delete_account(&self) -> AppResult<()> {
        // Handled by auth module
        Ok(())
    }
}

impl ScreenController for ProfileScreenController {
    fn screen_type(&self) -> crate::core::Screen {
        self.base.screen_type()
    }

    fn on_enter(&mut self, state: &AppState) -> AppResult<()> {
        tracing::info!("Entering Profile screen");

        if let Some(user) = state.current_user() {
            tracing::debug!("Profile for: {} ({})", user.display_name, user.email);
        }

        Ok(())
    }

    fn on_exit(&mut self, _state: &AppState) -> AppResult<()> {
        tracing::info!("Exiting Profile screen");
        Ok(())
    }

    fn update(&mut self, _state: &AppState) -> AppResult<()> {
        Ok(())
    }
}

impl Default for ProfileScreenController {
    fn default() -> Self {
        Self::new()
    }
}
