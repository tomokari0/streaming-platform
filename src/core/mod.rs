//! Core module - fundamental building blocks of the application

pub mod async_runtime;
pub mod config;
pub mod errors;
pub mod state;

pub use async_runtime::*;
pub use config::{config, init_config, AppConfig};
pub use errors::{AppError, AppResult};
pub use state::{
    global_state, init_state, AppState, PlaybackState, Screen, ThemeMode, UiState, UserSession,
};
