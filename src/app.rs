//! Main application structure and initialization

use crate::auth::AuthService;
use crate::core::async_runtime::init_runtime;
use crate::core::errors::AppError;
use crate::core::{init_config, init_state, AppConfig, AppResult, AppState};
use crate::database::DatabaseService;
use crate::services::Services;
use crate::streaming::StreamingService;
use crate::ui::Ui;
use std::sync::Arc;
use tracing::{error, info, Level};
use tracing_subscriber::{fmt, EnvFilter};

/// Main application
pub struct App {
    config: Arc<AppConfig>,
    state: &'static AppState,
    auth: Option<Arc<AuthService>>,
    database: Option<Arc<DatabaseService>>,
    streaming: Option<Arc<StreamingService>>,
    services: Option<Arc<Services>>,
    ui: Option<Ui>,
}

impl App {
    pub async fn new() -> AppResult<Self> {
        // Initialize config
        let config = Arc::new(init_config()?);

        // Initialize logging
        Self::init_logging(&config)?;

        info!("Starting Streaming Platform v{}", config.app.version);
        info!("Environment: {:?}", config.app.environment);

        // Initialize async runtime
        init_runtime()?;

        // Initialize global state
        let state = init_state();

        Ok(Self {
            config,
            state,
            auth: None,
            database: None,
            streaming: None,
            services: None,
            ui: None,
        })
    }

    fn init_logging(config: &AppConfig) -> AppResult<()> {
        let filter = EnvFilter::try_from_default_env().unwrap_or_else(|_| {
            EnvFilter::new(format!("streaming_platform={}", config.app.log_level))
        });

        fmt()
            .with_env_filter(filter)
            .with_target(false)
            .with_thread_ids(true)
            .with_file(true)
            .with_line_number(true)
            .init();

        Ok(())
    }

    /// Initialize all services
    pub async fn initialize_services(&mut self) -> AppResult<()> {
        info!("Initializing services...");

        // Auth service
        let auth = Arc::new(AuthService::new(self.state, &self.config)?);
        self.auth = Some(auth.clone());

        // Database service
        let database = Arc::new(DatabaseService::new(self.state, &self.config)?);
        self.database = Some(database.clone());

        // Streaming service
        let streaming = Arc::new(StreamingService::new(self.state)?);
        self.streaming = Some(streaming.clone());

        // Other services
        let services = Arc::new(Services::new(&self.config)?);
        self.services = Some(services.clone());

        Ok(())
    }

    /// Initialize UI with all controllers
    pub async fn initialize_ui(&mut self) -> AppResult<()> {
        info!("Initializing UI...");

        let auth = self
            .auth
            .clone()
            .ok_or_else(|| AppError::Internal("Auth service not initialized".to_string()))?;
        let database = self
            .database
            .clone()
            .ok_or_else(|| AppError::Internal("Database service not initialized".to_string()))?;
        let streaming = self
            .streaming
            .clone()
            .ok_or_else(|| AppError::Internal("Streaming service not initialized".to_string()))?;
        let services = self
            .services
            .clone()
            .ok_or_else(|| AppError::Internal("Services not initialized".to_string()))?;

        let ui = Ui::new(self.state, auth, database, streaming, services)?;
        self.ui = Some(ui);

        // Initialize UI controllers
        if let Some(ref ui) = self.ui {
            ui.ui_controller.initialize().await?;
        }

        Ok(())
    }

    /// Run the application
    pub fn run(&self) -> AppResult<()> {
        info!("Running application...");

        if let Some(ref ui) = self.ui {
            ui.run()?;
        } else {
            return Err(AppError::Internal("UI not initialized".to_string()));
        }

        Ok(())
    }

    /// Get auth service
    pub fn auth(&self) -> Option<&Arc<AuthService>> {
        self.auth.as_ref()
    }

    /// Get database service
    pub fn database(&self) -> Option<&Arc<DatabaseService>> {
        self.database.as_ref()
    }

    /// Get streaming service
    pub fn streaming(&self) -> Option<&Arc<StreamingService>> {
        self.streaming.as_ref()
    }

    /// Get services
    pub fn services(&self) -> Option<&Arc<Services>> {
        self.services.as_ref()
    }

    /// Get config
    pub fn config(&self) -> &AppConfig {
        &self.config
    }

    /// Get state
    pub fn state(&self) -> &'static AppState {
        self.state
    }

    /// Shutdown
    pub async fn shutdown(&self) {
        info!("Shutting down...");

        // Stop playback
        if let Some(streaming) = &self.streaming {
            streaming.stop().ok();
        }

        // Sign out
        if let Some(auth) = &self.auth {
            auth.sign_out().await.ok();
        }

        info!("Shutdown complete");
    }
}
