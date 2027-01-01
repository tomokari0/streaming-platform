//! Sidebar navigation component

use crate::core::errors::AppResult;
use crate::core::AppState;

/// Sidebar component for main navigation
pub struct Sidebar {
    state: &'static AppState,
}

impl Sidebar {
    pub fn new(state: &'static AppState) -> Self {
        Self { state }
    }

    /// Render sidebar (handled by Slint)
    pub fn render(&self) -> AppResult<()> {
        Ok(())
    }

    /// Get navigation items
    pub fn nav_items(&self) -> Vec<NavItem> {
        vec![
            NavItem {
                id: "home".to_string(),
                label: "Inicio".to_string(),
                icon: "home".to_string(),
            },
            NavItem {
                id: "browse".to_string(),
                label: "Explorar".to_string(),
                icon: "explore".to_string(),
            },
            NavItem {
                id: "my_list".to_string(),
                label: "Mi lista".to_string(),
                icon: "list".to_string(),
            },
            NavItem {
                id: "history".to_string(),
                label: "Historial".to_string(),
                icon: "history".to_string(),
            },
        ]
    }
}

/// Navigation item
#[derive(Debug, Clone)]
pub struct NavItem {
    pub id: String,
    pub label: String,
    pub icon: String,
}
