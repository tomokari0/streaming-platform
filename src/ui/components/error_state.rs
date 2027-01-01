//! Error state components

use crate::core::errors::AppResult;
use crate::core::AppState;

/// Error state component
pub struct ErrorState {
    state: &'static AppState,
}

impl ErrorState {
    pub fn new(state: &'static AppState) -> Self {
        Self { state }
    }

    pub fn render(&self, _error: &str) -> AppResult<()> {
        Ok(())
    }
}

/// Empty state component
pub struct EmptyState {
    state: &'static AppState,
}

impl EmptyState {
    pub fn new(state: &'static AppState) -> Self {
        Self { state }
    }

    pub fn render(&self, _message: &str) -> AppResult<()> {
        Ok(())
    }
}
