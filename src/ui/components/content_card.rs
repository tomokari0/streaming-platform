//! Content card component

use crate::core::errors::AppResult;
use crate::core::AppState;
use crate::models::MediaItem;

/// Content card component
pub struct ContentCard {
    state: &'static AppState,
}

impl ContentCard {
    pub fn new(state: &'static AppState) -> Self {
        Self { state }
    }

    pub fn render(&self, _item: &MediaItem) -> AppResult<()> {
        Ok(())
    }
}
