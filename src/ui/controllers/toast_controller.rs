//! Toast Controller - Handles toast notifications

use crate::core::{AppResult, AppState};
use std::sync::Arc;
use std::time::Duration;
use tokio::sync::Mutex;
use tracing::{debug, info};

pub struct ToastController {
    state: &'static AppState,
    pending_toasts: Arc<Mutex<Vec<Toast>>>,
}

#[derive(Debug, Clone)]
pub struct Toast {
    pub message: String,
    pub toast_type: String, // info, success, warning, error
    pub duration: Duration,
}

impl ToastController {
    pub fn new(state: &'static AppState) -> Self {
        Self {
            state,
            pending_toasts: Arc::new(Mutex::new(Vec::new())),
        }
    }

    pub async fn setup(&self) -> AppResult<()> {
        info!("Setting up toast controller");
        Ok(())
    }

    /// Show a toast notification
    pub async fn show(&self, message: &str, toast_type: &str) {
        debug!("Showing toast: {} ({})", message, toast_type);

        let toast = Toast {
            message: message.to_string(),
            toast_type: toast_type.to_string(),
            duration: Duration::from_secs(4),
        };

        // Add to pending toasts
        self.pending_toasts.lock().await.push(toast.clone());

        // Update UI state
        self.state.set_loading(false); // Just to trigger UI update
        self.state.set_error(None);

        // In a real implementation, this would trigger the toast UI
        // For now, we log it
        println!("[TOAST] [{}] {}", toast_type.to_uppercase(), message);
    }

    /// Show info toast
    pub async fn info(&self, message: &str) {
        self.show(message, "info").await;
    }

    /// Show success toast
    pub async fn success(&self, message: &str) {
        self.show(message, "success").await;
    }

    /// Show warning toast
    pub async fn warning(&self, message: &str) {
        self.show(message, "warning").await;
    }

    /// Show error toast
    pub async fn error(&self, message: &str) {
        self.show(message, "error").await;
    }

    /// Dismiss current toast
    pub async fn dismiss(&self) {
        debug!("Dismissing toast");

        self.pending_toasts.lock().await.clear();
    }

    /// Get pending toasts
    pub async fn get_pending(&self) -> Vec<Toast> {
        self.pending_toasts.lock().await.clone()
    }

    /// Clear all toasts
    pub async fn clear(&self) {
        self.pending_toasts.lock().await.clear();
    }
}
