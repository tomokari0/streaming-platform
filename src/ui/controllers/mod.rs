//! UI Controllers - Connect Slint UI with Services

pub mod auth_controller;
pub mod browse_controller;
pub mod detail_controller;
pub mod home_controller;
pub mod navigation_controller;
pub mod player_controller;
pub mod profile_controller;
pub mod settings_controller;
pub mod toast_controller;

use crate::auth::AuthService;
use crate::core::{AppResult, AppState, Screen};
use crate::database::DatabaseService;
use crate::services::Services;
use crate::streaming::StreamingService;
use std::sync::{Arc, Weak};
use tokio::sync::Mutex;
use tracing::{debug, error, info, warn};

/// Main UI Controller that coordinates all screen controllers
pub struct UiController {
    state: &'static AppState,
    auth_service: Arc<AuthService>,
    database_service: Arc<DatabaseService>,
    streaming_service: Arc<StreamingService>,
    services: Arc<Services>,
    auth_controller: auth_controller::AuthController,
    home_controller: home_controller::HomeController,
    browse_controller: browse_controller::BrowseController,
    detail_controller: detail_controller::DetailController,
    player_controller: player_controller::PlayerController,
    profile_controller: profile_controller::ProfileController,
    settings_controller: settings_controller::SettingsController,
    navigation_controller: navigation_controller::NavigationController,
    toast_controller: toast_controller::ToastController,
}

impl UiController {
    pub fn new(
        state: &'static AppState,
        auth_service: Arc<AuthService>,
        database_service: Arc<DatabaseService>,
        streaming_service: Arc<StreamingService>,
        services: Arc<Services>,
    ) -> Self {
        let auth_controller = auth_controller::AuthController::new(
            state,
            auth_service.clone(),
            database_service.clone(),
        );
        let home_controller = home_controller::HomeController::new(state, database_service.clone());
        let browse_controller =
            browse_controller::BrowseController::new(state, database_service.clone());
        let detail_controller = detail_controller::DetailController::new(
            state,
            database_service.clone(),
            streaming_service.clone(),
        );
        let player_controller =
            player_controller::PlayerController::new(state, streaming_service.clone());
        let profile_controller = profile_controller::ProfileController::new(
            state,
            auth_service.clone(),
            database_service.clone(),
        );
        let settings_controller = settings_controller::SettingsController::new(state);
        let navigation_controller = navigation_controller::NavigationController::new(state);
        let toast_controller = toast_controller::ToastController::new(state);

        Self {
            state,
            auth_service,
            database_service,
            streaming_service,
            services,
            auth_controller,
            home_controller,
            browse_controller,
            detail_controller,
            player_controller,
            profile_controller,
            settings_controller,
            navigation_controller,
            toast_controller,
        }
    }

    /// Initialize all controllers and set up callbacks
    pub async fn initialize(&self) -> AppResult<()> {
        info!("Initializing UI controllers...");

        // Initialize navigation
        self.navigation_controller
            .setup_navigation_callbacks()
            .await?;

        // Initialize auth callbacks
        self.auth_controller.setup_callbacks().await?;

        // Initialize home callbacks
        self.home_controller.setup_callbacks().await?;

        // Initialize browse callbacks
        self.browse_controller.setup_callbacks().await?;

        // Initialize detail callbacks
        self.detail_controller.setup_callbacks().await?;

        // Initialize player callbacks
        self.player_controller.setup_callbacks().await?;

        // Initialize profile callbacks
        self.profile_controller.setup_callbacks().await?;

        // Initialize settings callbacks
        self.settings_controller.setup_callbacks().await?;

        // Initialize toast
        self.toast_controller.setup().await?;

        // Restore session if exists
        if let Err(e) = self.auth_service.sign_out().await {
            debug!("No existing session to restore: {}", e);
        }

        // Try to load categories on startup
        if let Err(e) = self.database_service.load_categories().await {
            warn!("Failed to load categories on startup: {}", e);
        }

        info!("UI controllers initialized successfully");
        Ok(())
    }

    /// Get auth controller
    pub fn auth(&self) -> &auth_controller::AuthController {
        &self.auth_controller
    }

    /// Get home controller
    pub fn home(&self) -> &home_controller::HomeController {
        &self.home_controller
    }

    /// Get browse controller
    pub fn browse(&self) -> &browse_controller::BrowseController {
        &self.browse_controller
    }

    /// Get detail controller
    pub fn detail(&self) -> &detail_controller::DetailController {
        &self.detail_controller
    }

    /// Get player controller
    pub fn player(&self) -> &player_controller::PlayerController {
        &self.player_controller
    }

    /// Get profile controller
    pub fn profile(&self) -> &profile_controller::ProfileController {
        &self.profile_controller
    }

    /// Get settings controller
    pub fn settings(&self) -> &settings_controller::SettingsController {
        &self.settings_controller
    }

    /// Get navigation controller
    pub fn navigation(&self) -> &navigation_controller::NavigationController {
        &self.navigation_controller
    }

    /// Get toast controller
    pub fn toast(&self) -> &toast_controller::ToastController {
        &self.toast_controller
    }

    /// Show a toast notification
    pub fn show_toast(&self, message: &str, toast_type: &str) {
        self.toast_controller.show(message, toast_type);
    }

    /// Show error toast
    pub fn show_error(&self, message: &str) {
        self.show_toast(message, "error");
    }

    /// Show success toast
    pub fn show_success(&self, message: &str) {
        self.show_toast(message, "success");
    }

    /// Show warning toast
    pub fn show_warning(&self, message: &str) {
        self.show_toast(message, "warning");
    }

    /// Show info toast
    pub fn show_info(&self, message: &str) {
        self.show_toast(message, "info");
    }
}

/// Trait for screen controllers
#[async_trait::async_trait]
pub trait ScreenController {
    async fn setup_callbacks(&self) -> AppResult<()>;
    async fn on_enter(&self) -> AppResult<()>;
    async fn on_exit(&self) -> AppResult<()>;
    fn screen_type(&self) -> Screen;
}
