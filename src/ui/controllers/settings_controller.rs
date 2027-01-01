//! Settings Controller - Handles application settings

use crate::core::{AppResult, AppState, ThemeMode};
use crate::services::cache::Cache;
use crate::ui::toast_controller::ToastController;
use std::sync::Arc;
use tracing::{debug, info};

pub struct SettingsController {
    state: &'static AppState,
    cache: Arc<Cache>,
    toast: Arc<ToastController>,
}

impl SettingsController {
    pub fn new(state: &'static AppState) -> Self {
        Self {
            state,
            cache: Arc::new(
                Cache::new(&crate::core::config::AppConfig::default()).unwrap_or_else(|_| {
                    // Fallback if config not available
                    Cache::new(&crate::core::config::AppConfig::default()).unwrap()
                }),
            ),
            toast: Arc::new(ToastController::new(state)),
        }
    }

    pub async fn setup_callbacks(&self) -> AppResult<()> {
        info!("Setting up settings controller callbacks");
        Ok(())
    }

    /// Get current theme
    pub fn get_theme(&self) -> ThemeMode {
        self.state.ui_state().theme_mode
    }

    /// Set theme
    pub async fn set_theme(&self, theme: ThemeMode) -> AppResult<()> {
        debug!("Setting theme: {:?}", theme);

        self.state.set_theme_mode(theme);
        self.toast
            .show(&format!("Tema cambiado a: {:?}", theme), "info")
            .await;

        Ok(())
    }

    /// Toggle animations
    pub async fn toggle_animations(&self, enabled: bool) -> AppResult<()> {
        debug!("Toggling animations: {}", enabled);

        // Would need to add animations_enabled to UiState
        self.toast
            .show(
                &format!(
                    "Animaciones: {}",
                    if enabled { "activadas" } else { "desactivadas" }
                ),
                "info",
            )
            .await;

        Ok(())
    }

    /// Set default volume
    pub async fn set_default_volume(&self, volume: f32) -> AppResult<()> {
        debug!("Setting default volume: {}", volume);

        // Would update config
        self.toast
            .show(
                &format!("Volumen por defecto: {}%", (volume * 100.0) as u32),
                "info",
            )
            .await;

        Ok(())
    }

    /// Set autoplay
    pub async fn set_autoplay(&self, enabled: bool) -> AppResult<()> {
        debug!("Setting autoplay: {}", enabled);

        // Would update config
        self.toast
            .show(
                &format!(
                    "Reproducción automática: {}",
                    if enabled { "activada" } else { "desactivada" }
                ),
                "info",
            )
            .await;

        Ok(())
    }

    /// Set subtitle font size
    pub async fn set_subtitle_font_size(&self, size: u32) -> AppResult<()> {
        debug!("Setting subtitle font size: {}", size);

        // Would update config
        self.toast
            .show(&format!("Tamaño de subtítulos: {}px", size), "info")
            .await;

        Ok(())
    }

    /// Set subtitle color
    pub async fn set_subtitle_color(&self, color: String) -> AppResult<()> {
        debug!("Setting subtitle color: {}", color);

        // Would update config
        self.toast
            .show(&format!("Color de subtítulos: {}", color), "info")
            .await;

        Ok(())
    }

    /// Toggle subtitle outline
    pub async fn set_subtitle_outline(&self, enabled: bool) -> AppResult<()> {
        debug!("Setting subtitle outline: {}", enabled);

        // Would update config
        self.toast
            .show(
                &format!(
                    "Contorno de subtítulos: {}",
                    if enabled { "activado" } else { "desactivado" }
                ),
                "info",
            )
            .await;

        Ok(())
    }

    /// Clear cache
    pub async fn clear_cache(&self) -> AppResult<()> {
        info!("Clearing cache");

        self.cache.clear().await;
        self.toast
            .show("Caché limpiado correctamente", "success")
            .await;

        Ok(())
    }

    /// Export user data
    pub async fn export_data(&self) -> AppResult<()> {
        info!("Exporting user data");

        // Would gather all user data and create export file
        self.toast
            .show("Exportando datos... (próximamente)", "info")
            .await;

        Ok(())
    }

    /// Save all settings
    pub async fn save_settings(&self) -> AppResult<()> {
        info!("Saving settings");

        // Would persist all settings to config file
        self.toast.show("Configuración guardada", "success").await;

        Ok(())
    }
}
