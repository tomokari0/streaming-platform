//! Content detail screen controller

use crate::core::{AppResult, AppState};
use crate::models::MediaItem;
use crate::ui::screens::ScreenController;

pub struct DetailScreenController {
    base: super::BaseScreenController,
    current_media_id: Option<String>,
}

impl DetailScreenController {
    pub fn new() -> Self {
        Self {
            base: super::BaseScreenController::new(crate::core::Screen::Detail {
                media_id: String::new(),
            }),
            current_media_id: None,
        }
    }

    pub fn set_media(&mut self, media: MediaItem, state: &AppState) {
        self.current_media_id = Some(media.id.clone());
        // Update detail view with media info
        state.set_screen(crate::core::Screen::Detail { media_id: media.id });
    }

    pub fn play(&self, state: &AppState) {
        if let Some(id) = &self.current_media_id {
            state.set_screen(crate::core::Screen::Player {
                media_id: id.clone(),
            });
        }
    }

    pub fn toggle_my_list(&self, state: &AppState) {
        if let Some(id) = &self.current_media_id {
            if state.is_in_my_list(id) {
                state.remove_from_my_list(id);
            } else {
                // Would need media item to add
            }
        }
    }
}

impl ScreenController for DetailScreenController {
    fn screen_type(&self) -> crate::core::Screen {
        self.base.screen_type()
    }

    fn on_enter(&mut self, state: &AppState) -> AppResult<()> {
        tracing::info!("Entering Detail screen");

        // Extract media_id from current screen
        if let crate::core::Screen::Detail { media_id } = state.current_screen() {
            self.current_media_id = Some(media_id);
        }

        Ok(())
    }

    fn on_exit(&mut self, _state: &AppState) -> AppResult<()> {
        tracing::info!("Exiting Detail screen");
        Ok(())
    }

    fn update(&mut self, _state: &AppState) -> AppResult<()> {
        Ok(())
    }
}

impl Default for DetailScreenController {
    fn default() -> Self {
        Self::new()
    }
}
