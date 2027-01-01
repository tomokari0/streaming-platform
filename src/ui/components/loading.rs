//! Loading state components

use crate::core::errors::AppResult;
use crate::core::AppState;

/// Loading component
pub struct Loading {
    state: &'static AppState,
}

impl Loading {
    pub fn new(state: &'static AppState) -> Self {
        Self { state }
    }

    pub fn render(&self) -> AppResult<()> {
        Ok(())
    }
}

/// Skeleton loader for content placeholders
pub struct SkeletonLoader {
    state: &'static AppState,
}

impl SkeletonLoader {
    pub fn new(state: &'static AppState) -> Self {
        Self { state }
    }

    pub fn render(&self) -> AppResult<()> {
        Ok(())
    }
}
