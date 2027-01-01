//! Browse Controller - Handles explore/search screen logic

use crate::core::{AppResult, AppState};
use crate::database::DatabaseService;
use crate::models::{Category, MediaItem};
use crate::ui::toast_controller::ToastController;
use std::sync::Arc;
use tracing::{debug, info, warn};

pub struct BrowseController {
    state: &'static AppState,
    database_service: Arc<DatabaseService>,
    toast: Arc<ToastController>,
}

impl BrowseController {
    pub fn new(state: &'static AppState, database_service: Arc<DatabaseService>) -> Self {
        Self {
            state,
            database_service,
            toast: Arc::new(ToastController::new(state)),
        }
    }

    pub async fn setup_callbacks(&self) -> AppResult<()> {
        info!("Setting up browse controller callbacks");
        Ok(())
    }

    /// Load categories for filter bar
    pub async fn load_categories(&self) -> AppResult<()> {
        debug!("Loading categories for browse");

        if let Err(e) = self.database_service.load_categories().await {
            warn!("Failed to load categories: {}", e);
            self.toast
                .show("No se pudieron cargar las categorías", "warning")
                .await;
        }

        Ok(())
    }

    /// Search content
    pub async fn search(&self, query: String) -> AppResult<()> {
        debug!("Searching for: {}", query);

        self.state.set_search_query(query.clone());
        self.state.set_loading(true);

        // In a real implementation, this would query Firestore
        // For now, we'll use mock data
        if !query.is_empty() {
            self.load_mock_search_results(query).await;
        }

        self.state.set_loading(false);
        Ok(())
    }

    /// Select a category filter
    pub async fn select_category(&self, category_id: String) -> AppResult<()> {
        debug!("Selecting category: {}", category_id);

        self.state.set_selected_category(if category_id.is_empty() {
            None
        } else {
            Some(category_id.clone())
        });
        self.state.set_loading(true);

        if !category_id.is_empty() {
            self.load_category_content(category_id).await;
        }

        self.state.set_loading(false);
        Ok(())
    }

    /// Clear all filters
    pub async fn clear_filters(&self) -> AppResult<()> {
        debug!("Clearing filters");

        self.state.set_search_query(String::new());
        self.state.set_selected_category(None);
        self.state.set_loading(true);

        // Load all content
        self.load_mock_all_content().await;

        self.state.set_loading(false);
        Ok(())
    }

    /// Load mock search results
    async fn load_mock_search_results(&self, query: String) {
        let results = vec![
            MediaItem::new_movie(
                format!("search-{}-1", query.replace(' ', "-")),
                format!("Resultado para: {}", query),
                format!("Descripción del resultado para '{}'", query),
            ),
            MediaItem::new_movie(
                format!("search-{}-2", query.replace(' ', "-")),
                format!("Otro resultado: {}", query),
                format!("Más contenido relacionado con '{}'", query),
            ),
        ];

        // In a real implementation, this would update a search results field in state
        // For now, we just log
        info!("Mock search results loaded for: {}", query);
    }

    /// Load content for a specific category
    async fn load_category_content(&self, category_id: String) {
        info!("Loading content for category: {}", category_id);

        // Mock content for category
        let content = vec![MediaItem::new_movie(
            format!("cat-{}-1", category_id),
            format!("Película de {}", category_id),
            format!("Descripción de la película en la categoría {}", category_id),
        )];

        info!("Mock category content loaded for: {}", category_id);
    }

    /// Load all content (no filters)
    async fn load_mock_all_content(&self) {
        info!("Loading all content");
        // Would load all content from Firestore
    }

    /// Get current search query
    pub fn get_search_query(&self) -> String {
        self.state.ui_state().search_query
    }

    /// Get selected category
    pub fn get_selected_category(&self) -> Option<String> {
        self.state.ui_state().selected_category
    }

    /// Get categories for filter bar
    pub fn get_categories(&self) -> Vec<Category> {
        self.state.active_categories()
    }

    /// Get featured categories
    pub fn get_featured_categories(&self) -> Vec<Category> {
        self.state.featured_categories()
    }
}
