//! Carousel component for content rows

use crate::core::errors::AppResult;
use crate::core::AppState;
use crate::models::MediaItem;

/// Carousel component
pub struct Carousel {
    state: &'static AppState,
}

impl Carousel {
    pub fn new(state: &'static AppState) -> Self {
        Self { state }
    }

    pub fn render(&self, _items: &[MediaItem]) -> AppResult<()> {
        Ok(())
    }
}
