//! Screen implementations

pub mod browse;
pub mod detail;
pub mod history;
pub mod home;
pub mod my_list;
pub mod player;
pub mod profile;
pub mod settings;

use crate::core::errors::AppResult;
use crate::core::{AppState, Screen};

/// Trait for screen controllers
pub trait ScreenController {
    fn screen_type(&self) -> Screen;
    fn on_enter(&mut self, state: &AppState) -> AppResult<()>;
    fn on_exit(&mut self, state: &AppState) -> AppResult<()>;
    fn update(&mut self, state: &AppState) -> AppResult<()>;
}

/// Base screen controller with common functionality
pub struct BaseScreenController {
    screen_type: Screen,
}

impl BaseScreenController {
    pub fn new(screen_type: Screen) -> Self {
        Self { screen_type }
    }
}

impl ScreenController for BaseScreenController {
    fn screen_type(&self) -> Screen {
        self.screen_type.clone()
    }

    fn on_enter(&mut self, _state: &AppState) -> AppResult<()> {
        Ok(())
    }

    fn on_exit(&mut self, _state: &AppState) -> AppResult<()> {
        Ok(())
    }

    fn update(&mut self, _state: &AppState) -> AppResult<()> {
        Ok(())
    }
}
