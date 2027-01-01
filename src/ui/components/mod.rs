//! Reusable UI components

pub mod carousel;
pub mod category_section;
pub mod content_card;
pub mod error_state;
pub mod header;
pub mod loading;
pub mod sidebar;

use crate::core::errors::AppResult;
use crate::core::AppState;

/// Component trait for UI components
pub trait Component {
    fn render(&self, state: &AppState) -> AppResult<()>;
    fn update(&mut self, state: &AppState) -> AppResult<()>;
}

/// Base component with common functionality
pub struct BaseComponent {
    name: String,
}

impl BaseComponent {
    pub fn new(name: impl Into<String>) -> Self {
        Self { name: name.into() }
    }
}

impl Component for BaseComponent {
    fn render(&self, _state: &AppState) -> AppResult<()> {
        Ok(())
    }

    fn update(&mut self, _state: &AppState) -> AppResult<()> {
        Ok(())
    }
}
