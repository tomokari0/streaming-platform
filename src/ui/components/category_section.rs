//! Category section component

use crate::core::errors::AppResult;
use crate::core::AppState;
use crate::models::Category;

/// Category section component
pub struct CategorySection {
    state: &'static AppState,
}

impl CategorySection {
    pub fn new(state: &'static AppState) -> Self {
        Self { state }
    }

    pub fn render(&self, _categories: &[Category]) -> AppResult<()> {
        Ok(())
    }
}
