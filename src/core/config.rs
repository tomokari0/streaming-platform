//! Configuration management for the streaming platform

use std::path::PathBuf;
use std::sync::Arc;
use std::sync::OnceLock;

use dirs;
use serde::{Deserialize, Serialize};
use thiserror::Error;
use tracing::{debug, info, warn};

use crate::core::errors::{AppError, ConfigError};

static CONFIG_INSTANCE: OnceLock<Arc<AppConfig>> = OnceLock::new();

/// Main application configuration
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct AppConfig {
    pub app: AppSettings,
    pub window: WindowSettings,
    pub firebase: FirebaseSettings,
    pub gstreamer: GStreamerSettings,
    pub cache: CacheSettings,
    pub network: NetworkSettings,
    pub player: PlayerSettings,
    pub ui: UiSettings,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct AppSettings {
    pub name: String,
    pub version: String,
    pub environment: Environment,
    pub log_level: LogLevel,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum Environment {
    Development,
    Staging,
    Production,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum LogLevel {
    Trace,
    Debug,
    Info,
    Warn,
    Error,
}

impl From<LogLevel> for tracing::Level {
    fn from(level: LogLevel) -> Self {
        match level {
            LogLevel::Trace => tracing::Level::TRACE,
            LogLevel::Debug => tracing::Level::DEBUG,
            LogLevel::Info => tracing::Level::INFO,
            LogLevel::Warn => tracing::Level::WARN,
            LogLevel::Error => tracing::Level::ERROR,
        }
    }
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct WindowSettings {
    pub title: String,
    pub width: i32,
    pub height: i32,
    pub min_width: i32,
    pub min_height: i32,
    pub resizable: bool,
    pub fullscreen: bool,
    pub vsync: bool,
    pub theme: ThemeMode,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum ThemeMode {
    Dark,
    Light,
    System,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct FirebaseSettings {
    pub api_key: String,
    pub project_id: String,
    pub auth_domain: String,
    pub storage_bucket: String,
    pub google_client_id: Option<String>,
    pub google_client_secret: Option<String>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct GStreamerSettings {
    pub hw_accel: HwAccelMode,
    pub buffer_duration_ms: u64,
    pub low_latency: bool,
    pub gapless: bool,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum HwAccelMode {
    Auto,
    Vaapi,
    Nvdec,
    Dxva2,
    Videotoolbox,
    None,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct CacheSettings {
    pub metadata_ttl_secs: u64,
    pub image_cache_size_mb: u64,
    pub persistent: bool,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct NetworkSettings {
    pub request_timeout_secs: u64,
    pub max_connections: usize,
    pub retry_attempts: u32,
    pub retry_base_delay_ms: u64,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct PlayerSettings {
    pub default_volume: f32,
    pub remember_position: bool,
    pub autoplay_next: bool,
    pub subtitle_font_size: u32,
    pub subtitle_color: String,
    pub subtitle_outline: bool,
    pub subtitle_background: String,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct UiSettings {
    pub animation_duration_ms: u64,
    pub placeholder_color: String,
    pub accent_color: String,
    pub animations_enabled: bool,
    pub compact_mode: bool,
}

impl Default for AppConfig {
    fn default() -> Self {
        Self {
            app: AppSettings {
                name: "Streaming Platform".to_string(),
                version: env!("CARGO_PKG_VERSION").to_string(),
                environment: Environment::Development,
                log_level: LogLevel::Debug,
            },
            window: WindowSettings {
                title: "Streaming Platform".to_string(),
                width: 1280,
                height: 720,
                min_width: 1024,
                min_height: 600,
                resizable: true,
                fullscreen: false,
                vsync: true,
                theme: ThemeMode::Dark,
            },
            firebase: FirebaseSettings {
                api_key: String::new(),
                project_id: String::new(),
                auth_domain: String::new(),
                storage_bucket: String::new(),
                google_client_id: None,
                google_client_secret: None,
            },
            gstreamer: GStreamerSettings {
                hw_accel: HwAccelMode::Auto,
                buffer_duration_ms: 5000,
                low_latency: false,
                gapless: true,
            },
            cache: CacheSettings {
                metadata_ttl_secs: 3600,
                image_cache_size_mb: 100,
                persistent: true,
            },
            network: NetworkSettings {
                request_timeout_secs: 30,
                max_connections: 10,
                retry_attempts: 3,
                retry_base_delay_ms: 1000,
            },
            player: PlayerSettings {
                default_volume: 0.8,
                remember_position: true,
                autoplay_next: false,
                subtitle_font_size: 18,
                subtitle_color: "#FFFFFF".to_string(),
                subtitle_outline: true,
                subtitle_background: "#00000080".to_string(),
            },
            ui: UiSettings {
                animation_duration_ms: 200,
                placeholder_color: "#1E1E1E".to_string(),
                accent_color: "#E50914".to_string(),
                animations_enabled: true,
                compact_mode: false,
            },
        }
    }
}

impl AppConfig {
    /// Load configuration from file and environment variables
    pub fn load() -> Result<Arc<Self>, AppError> {
        if let Some(config) = CONFIG_INSTANCE.get() {
            return Ok(config.clone());
        }

        let config = Self::load_from_sources()?;
        let config = Arc::new(config);
        CONFIG_INSTANCE.set(config.clone()).ok();
        Ok(config)
    }

    fn load_from_sources() -> Result<Self, AppError> {
        // Start with defaults
        let mut config = Self::default();

        // Load from config file if exists
        if let Some(config_path) = Self::config_file_path() {
            if config_path.exists() {
                debug!("Loading config from: {}", config_path.display());
                let content = std::fs::read_to_string(&config_path)?;
                let file_config: Self = toml::from_str(&content)?;
                config = config.merge(file_config);
            }
        }

        // Override with environment variables
        config = config.apply_env_overrides()?;

        // Validate required fields
        config.validate()?;

        info!("Configuration loaded successfully");
        Ok(config)
    }

    fn config_file_path() -> Option<PathBuf> {
        // Try local config first (for development)
        let local_path = PathBuf::from("config/local.toml");
        if local_path.exists() {
            return Some(local_path);
        }

        // Try config directory
        let config_path = PathBuf::from("config/app.toml");
        if config_path.exists() {
            return Some(config_path);
        }

        // Try system config directory
        if let Some(config_dir) = dirs::config_dir() {
            let system_path = config_dir.join("streaming-platform").join("config.toml");
            if system_path.exists() {
                return Some(system_path);
            }
        }

        None
    }

    fn merge(mut self, other: Self) -> Self {
        // Merge non-empty values from other
        if other.app.environment != Environment::Development {
            self.app.environment = other.app.environment;
        }
        if other.app.log_level != LogLevel::Debug {
            self.app.log_level = other.app.log_level;
        }
        self.window = other.window;
        if !other.firebase.api_key.is_empty() {
            self.firebase = other.firebase;
        }
        self.gstreamer = other.gstreamer;
        self.cache = other.cache;
        self.network = other.network;
        self.player = other.player;
        self.ui = other.ui;
        self
    }

    fn apply_env_overrides(mut self) -> Result<Self, AppError> {
        // Firebase
        if let Ok(val) = std::env::var("FIREBASE_API_KEY") {
            self.firebase.api_key = val;
        }
        if let Ok(val) = std::env::var("FIREBASE_PROJECT_ID") {
            self.firebase.project_id = val;
        }
        if let Ok(val) = std::env::var("FIREBASE_AUTH_DOMAIN") {
            self.firebase.auth_domain = val;
        }
        if let Ok(val) = std::env::var("FIREBASE_STORAGE_BUCKET") {
            self.firebase.storage_bucket = val;
        }
        if let Ok(val) = std::env::var("GOOGLE_CLIENT_ID") {
            self.firebase.google_client_id = Some(val);
        }
        if let Ok(val) = std::env::var("GOOGLE_CLIENT_SECRET") {
            self.firebase.google_client_secret = Some(val);
        }

        // App
        if let Ok(val) = std::env::var("APP_ENV") {
            self.app.environment = match val.to_lowercase().as_str() {
                "production" => Environment::Production,
                "staging" => Environment::Staging,
                _ => Environment::Development,
            };
        }
        if let Ok(val) = std::env::var("APP_LOG_LEVEL") {
            self.app.log_level = match val.to_lowercase().as_str() {
                "trace" => LogLevel::Trace,
                "debug" => LogLevel::Debug,
                "info" => LogLevel::Info,
                "warn" => LogLevel::Warn,
                "error" => LogLevel::Error,
                _ => LogLevel::Debug,
            };
        }

        Ok(self)
    }

    fn validate(&self) -> Result<(), AppError> {
        if self.firebase.api_key.is_empty() {
            warn!("FIREBASE_API_KEY not set - authentication will not work");
        }
        if self.firebase.project_id.is_empty() {
            warn!("FIREBASE_PROJECT_ID not set - Firestore will not work");
        }
        if self.firebase.auth_domain.is_empty() {
            warn!("FIREBASE_AUTH_DOMAIN not set");
        }

        Ok(())
    }

    /// Get the log level as tracing::Level
    pub fn log_level(&self) -> tracing::Level {
        self.app.log_level.into()
    }

    /// Check if running in production
    pub fn is_production(&self) -> bool {
        matches!(self.app.environment, Environment::Production)
    }
}

/// Get the global configuration instance
pub fn config() -> Arc<AppConfig> {
    CONFIG_INSTANCE
        .get()
        .cloned()
        .expect("Configuration not initialized. Call AppConfig::load() first.")
}

/// Initialize configuration (called at startup)
pub fn init_config() -> Result<Arc<AppConfig>, AppError> {
    AppConfig::load()
}
