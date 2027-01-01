//! Browse/Explore screen controller

use crate::core::{AppResult, AppState};
use crate::models::{Category, MediaItem};
use crate::ui::screens::ScreenController;

pub struct BrowseScreenController {
    base: super::BaseScreenController,
    selected_category: Option<String>,
    search_query: String,
}

impl BrowseScreenController {
    pub fn new() -> Self {
        Self {
            base: super::BaseScreenController::new(crate::core::Screen::Browse),
            selected_category: None,
            search_query: String::new(),
        }
    }

    pub fn set_categories(&self, state: &AppState, categories: Vec<Category>) {
        state.set_categories(categories);
    }

    pub fn set_content(&self, state: &AppState, items: Vec<MediaItem>) {
        // Content for selected category or search results
        // Could use a separate field in state
    }

    pub fn select_category(&mut self, category_id: Option<String>, state: &AppState) {
        self.selected_category = category_id.clone();
        state.set_selected_category(category_id);
    }

    pub fn search(&mut self, query: String, state: &AppState) {
        self.search_query = query.clone();
        state.set_search_query(query);
    }
}

impl ScreenController for BrowseScreenController {
    fn screen_type(&self) -> crate::core::Screen {
        self.base.screen_type()
    }

    fn on_enter(&mut self, state: &AppState) -> AppResult<()> {
        tracing::info!("Entering Browse screen");

        // Load all categories if not loaded
        if state.categories().is_empty() {
            state.set_loading(true);
        }

        Ok(())
    }

    fn on_exit(&mut self, _state: &AppState) -> AppResult<()> {
        tracing::info!("Exiting Browse screen");
        Ok(())
    }

    fn update(&mut self, state: &AppState) -> AppResult<()> {
        let categories = state.categories();
        let active_categories: Vec<_> = categories.iter().filter(|c| c.is_active).collect();

        tracing::debug!(
            "Browse screen update: {} active categories",
            active_categories.len()
        );

        Ok(())
    }
}

impl Default for BrowseScreenController {
    fn default() -> Self {
        Self::new()
    }
}
