//! Header component with search and user menu

use crate::core::errors::AppResult;
use crate::core::AppState;

/// Header component
pub struct Header {
    state: &'static AppState,
}

impl Header {
    pub fn new(state: &'static AppState) -> Self {
        Self { state }
    }

    pub fn render(&self) -> AppResult<()> {
        Ok(())
    }
}
