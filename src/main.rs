//! Streaming Platform - Native Desktop Streaming Application
//!
//! A cross-platform streaming platform built with Rust, Slint, GStreamer, and Firebase.

mod app;
mod auth;
mod core;
mod database;
mod models;
mod services;
mod streaming;
mod ui;

use crate::app::App;
use crate::core::errors::AppError;
use tracing::{error, info};

#[tokio::main]
async fn main() -> Result<(), AppError> {
    // Initialize panic hook for better error reporting
    std::panic::set_hook(Box::new(|panic_info| {
        error!("Panic occurred: {:?}", panic_info);
        if let Some(location) = panic_info.location() {
            error!(
                "Location: {}:{}:{}",
                location.file(),
                location.line(),
                location.column()
            );
        }
    }));

    info!("Starting Streaming Platform...");

    // Create and initialize app
    let mut app = App::new().await?;

    // Initialize services
    app.initialize_services().await?;

    // Initialize UI
    app.initialize_ui()?;

    // Run the application (blocking)
    let result = app.run();

    // Shutdown
    app.shutdown().await;

    result
}

/// Entry point for testing
#[cfg(test)]
mod tests {
    use super::*;

    #[tokio::test]
    async fn test_app_creation() {
        let app = App::new().await;
        assert!(app.is_ok());
    }
}
