//! Home Controller - Handles home screen logic

use crate::core::{AppResult, AppState};
use crate::database::DatabaseService;
use crate::models::{Category, MediaItem};
use crate::ui::toast_controller::ToastController;
use std::sync::Arc;
use tracing::{debug, info, warn};

pub struct HomeController {
    state: &'static AppState,
    database_service: Arc<DatabaseService>,
    toast: Arc<ToastController>,
}

impl HomeController {
    pub fn new(state: &'static AppState, database_service: Arc<DatabaseService>) -> Self {
        Self {
            state,
            database_service,
            toast: Arc::new(ToastController::new(state)),
        }
    }

    pub async fn setup_callbacks(&self) -> AppResult<()> {
        info!("Setting up home controller callbacks");
        Ok(())
    }

    /// Load featured content and categories
    pub async fn load_home_data(&self) -> AppResult<()> {
        debug!("Loading home data");

        self.state.set_loading(true);

        // Load categories
        if let Err(e) = self.database_service.load_categories().await {
            warn!("Failed to load categories: {}", e);
            self.toast
                .show("No se pudieron cargar las categorías", "warning")
                .await;
        }

        // In a real implementation, we would load featured content from Firestore
        // For now, we'll use mock data to demonstrate the UI
        self.load_mock_featured_content().await;

        self.state.set_loading(false);
        Ok(())
    }

    /// Load mock featured content for UI demonstration
    async fn load_mock_featured_content(&self) {
        let featured = vec![
            MediaItem::new_movie(
                "featured-1".to_string(),
                "Stranger Things".to_string(),
                "Cuando un niño desaparece, un pueblo descubre un misterio que involucra experimentos secretos, fuerzas sobrenaturales y una niña extraña.".to_string()
            ),
            MediaItem::new_movie(
                "featured-2".to_string(),
                "The Crown".to_string(),
                "Esta serie dramática sigue los eventos políticos y los romances de la reina Isabel II y la familia real británica.".to_string()
            ),
            MediaItem::new_movie(
                "featured-3".to_string(),
                "Breaking Bad".to_string(),
                "Un profesor de química convertido en fabricante de metanfetaminas se asocia con un ex alumno para asegurar el futuro de su familia.".to_string()
            ),
        ];

        // Add some metadata for display
        for item in &mut featured {
            item.poster_url = Some("https://via.placeholder.com/300x450".to_string());
            item.backdrop_url = Some("https://via.placeholder.com/1920x1080".to_string());
            item.rating = Some(9.0 + (item.id.chars().last().unwrap() as f32 - '0' as f32) * 0.1);
            item.maturity_rating = Some("TV-MA".to_string());
            item.duration_ms = Some(3600000); // 1 hour
            item.release_year = Some(2020);
            item.is_featured = true;
        }

        self.state.set_featured_content(featured);

        // Mock continue watching
        let continue_watching = vec![
            MediaItem::new_movie(
                "cw-1".to_string(),
                "The Witcher".to_string(),
                "Geralt de Rivia, un cazador de monstruos mutante, viaja hacia su destino en un mundo turbulento donde las personas suelen ser más malvadas que las bestias.".to_string()
            ),
        ];

        for item in &mut continue_watching {
            item.poster_url = Some("https://via.placeholder.com/300x450".to_string());
            item.rating = Some(8.2);
        }

        self.state.set_continue_watching(continue_watching);
    }

    /// Get featured content
    pub fn get_featured_content(&self) -> Vec<MediaItem> {
        self.state.featured_content()
    }

    /// Get continue watching
    pub fn get_continue_watching(&self) -> Vec<MediaItem> {
        self.state.continue_watching()
    }

    /// Get categories
    pub fn get_categories(&self) -> Vec<Category> {
        self.state.active_categories()
    }

    /// Get featured categories
    pub fn get_featured_categories(&self) -> Vec<Category> {
        self.state.featured_categories()
    }

    /// Refresh home data
    pub async fn refresh(&self) -> AppResult<()> {
        self.load_home_data().await
    }
}
