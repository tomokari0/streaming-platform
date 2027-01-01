//! Home screen controller

use crate::core::{AppResult, AppState};
use crate::models::MediaItem;
use crate::ui::screens::ScreenController;

pub struct HomeScreenController {
    base: super::BaseScreenController,
}

impl HomeScreenController {
    pub fn new() -> Self {
        Self {
            base: super::BaseScreenController::new(crate::core::Screen::Home),
        }
    }

    pub fn set_featured_content(&self, state: &AppState, items: Vec<MediaItem>) {
        state.set_featured_content(items);
    }

    pub fn set_continue_watching(&self, state: &AppState, items: Vec<MediaItem>) {
        state.set_continue_watching(items);
    }

    pub fn set_categories(&self, state: &AppState, categories: Vec<crate::models::Category>) {
        state.set_categories(categories);
    }
}

impl ScreenController for HomeScreenController {
    fn screen_type(&self) -> crate::core::Screen {
        self.base.screen_type()
    }

    fn on_enter(&mut self, state: &AppState) -> AppResult<()> {
        tracing::info!("Entering Home screen");

        // Trigger data loading via callbacks to backend
        // The actual loading is done by the app logic

        Ok(())
    }

    fn on_exit(&mut self, _state: &AppState) -> AppResult<()> {
        tracing::info!("Exiting Home screen");
        Ok(())
    }

    fn update(&mut self, state: &AppState) -> AppResult<()> {
        // Update UI with current state
        let featured = state.featured_content();
        let continue_watching = state.continue_watching();
        let categories = state.active_categories();

        tracing::debug!(
            "Home screen update: {} featured, {} continue watching, {} categories",
            featured.len(),
            continue_watching.len(),
            categories.len()
        );

        Ok(())
    }
}

impl Default for HomeScreenController {
    fn default() -> Self {
        Self::new()
    }
}
