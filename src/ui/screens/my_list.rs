//! My List screen controller

use crate::core::{AppResult, AppState};
use crate::models::MediaItem;
use crate::ui::screens::ScreenController;

pub struct MyListScreenController {
    base: super::BaseScreenController,
}

impl MyListScreenController {
    pub fn new() -> Self {
        Self {
            base: super::BaseScreenController::new(crate::core::Screen::MyList),
        }
    }

    pub fn load_my_list(&self, state: &AppState) {
        // My list loaded from Firestore and cached in state
    }

    pub fn add_item(&self, state: &AppState, item: MediaItem) {
        state.add_to_my_list(item);
    }

    pub fn remove_item(&self, state: &AppState, media_id: &str) {
        state.remove_from_my_list(media_id);
    }

    pub fn is_in_list(&self, state: &AppState, media_id: &str) -> bool {
        state.is_in_my_list(media_id)
    }
}

impl ScreenController for MyListScreenController {
    fn screen_type(&self) -> crate::core::Screen {
        self.base.screen_type()
    }

    fn on_enter(&mut self, state: &AppState) -> AppResult<()> {
        tracing::info!("Entering My List screen");

        let my_list = state.my_list();
        tracing::debug!("My List items: {}", my_list.len());

        Ok(())
    }

    fn on_exit(&mut self, _state: &AppState) -> AppResult<()> {
        tracing::info!("Exiting My List screen");
        Ok(())
    }

    fn update(&mut self, state: &AppState) -> AppResult<()> {
        let my_list = state.my_list();
        tracing::debug!("My List screen update: {} items", my_list.len());
        Ok(())
    }
}

impl Default for MyListScreenController {
    fn default() -> Self {
        Self::new()
    }
}
