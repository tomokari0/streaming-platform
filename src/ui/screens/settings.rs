//! Settings screen controller

use crate::core::{AppResult, AppState, ThemeMode};
use crate::ui::screens::ScreenController;

pub struct SettingsScreenController {
    base: super::BaseScreenController,
}

impl SettingsScreenController {
    pub fn new() -> Self {
        Self {
            base: super::BaseScreenController::new(crate::core::Screen::Settings),
        }
    }

    pub fn theme_mode(&self, state: &AppState) -> ThemeMode {
        state.ui_state().theme_mode
    }

    pub fn set_theme_mode(&self, state: &AppState, theme: ThemeMode) {
        state.set_theme_mode(theme);
    }

    pub fn toggle_animations(&self, state: &AppState) {
        // Would need to add to UiState
    }

    pub fn set_playback_quality(&self, _quality: &str) {
        // Handled by player settings
    }

    pub fn set_subtitle_defaults(&self, _font_size: u32, _color: &str) {
        // Handled by player settings
    }

    pub fn clear_cache(&self, _state: &AppState) -> AppResult<()> {
        // Clear image cache, metadata cache
        Ok(())
    }

    pub fn export_data(&self) -> AppResult<String> {
        // Export user data (GDPR)
        Ok(String::new())
    }
}

impl ScreenController for SettingsScreenController {
    fn screen_type(&self) -> crate::core::Screen {
        self.base.screen_type()
    }

    fn on_enter(&mut self, state: &AppState) -> AppResult<()> {
        tracing::info!("Entering Settings screen");

        let theme = state.ui_state().theme_mode;
        tracing::debug!("Current theme: {:?}", theme);

        Ok(())
    }

    fn on_exit(&mut self, _state: &AppState) -> AppResult<()> {
        tracing::info!("Exiting Settings screen");
        Ok(())
    }

    fn update(&mut self, _state: &AppState) -> AppResult<()> {
        Ok(())
    }
}

impl Default for SettingsScreenController {
    fn default() -> Self {
        Self::new()
    }
}
