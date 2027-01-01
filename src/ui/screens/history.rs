//! History screen controller

use crate::core::{AppResult, AppState};
use crate::models::MediaItem;
use crate::ui::screens::ScreenController;

pub struct HistoryScreenController {
    base: super::BaseScreenController,
}

impl HistoryScreenController {
    pub fn new() -> Self {
        Self {
            base: super::BaseScreenController::new(crate::core::Screen::History),
        }
    }

    pub fn load_history(&self, state: &AppState) {
        // History is loaded from Firestore and cached in state
    }

    pub fn clear_history(&self, state: &AppState) {
        state.set_history(Vec::new());
        // Also clear from Firestore
    }

    pub fn remove_item(&self, state: &AppState, media_id: &str) {
        let mut history = state.history();
        history.retain(|item| item.id != media_id);
        state.set_history(history);
    }
}

impl ScreenController for HistoryScreenController {
    fn screen_type(&self) -> crate::core::Screen {
        self.base.screen_type()
    }

    fn on_enter(&mut self, state: &AppState) -> AppResult<()> {
        tracing::info!("Entering History screen");

        let history = state.history();
        tracing::debug!("History items: {}", history.len());

        Ok(())
    }

    fn on_exit(&mut self, _state: &AppState) -> AppResult<()> {
        tracing::info!("Exiting History screen");
        Ok(())
    }

    fn update(&mut self, state: &AppState) -> AppResult<()> {
        let history = state.history();
        tracing::debug!("History screen update: {} items", history.len());
        Ok(())
    }
}

impl Default for HistoryScreenController {
    fn default() -> Self {
        Self::new()
    }
}
