//! Theme management

use crate::core::errors::AppResult;
use crate::core::{AppState, ThemeMode};

/// Theme manager for handling dark/light/system themes
pub struct ThemeManager {
    current_theme: ThemeMode,
}

impl ThemeManager {
    pub fn new() -> Self {
        Self {
            current_theme: ThemeMode::Dark,
        }
    }

    pub fn current_theme(&self) -> ThemeMode {
        self.current_theme
    }

    pub fn set_theme(&mut self, theme: ThemeMode, state: &AppState) {
        self.current_theme = theme;
        state.set_theme_mode(theme);

        // Apply theme to Slint
        self.apply_theme(theme);
    }

    pub fn toggle_theme(&mut self, state: &AppState) {
        let new_theme = match self.current_theme {
            ThemeMode::Dark => ThemeMode::Light,
            ThemeMode::Light => ThemeMode::Dark,
            ThemeMode::System => ThemeMode::Dark,
        };
        self.set_theme(new_theme, state);
    }

    fn apply_theme(&self, theme: ThemeMode) {
        // Theme is primarily handled in Slint via CSS/classes
        // This could extend to modify global properties
        tracing::debug!("Applying theme: {:?}", theme);

        match theme {
            ThemeMode::Dark => {
                // Dark theme is default in Slint
            }
            ThemeMode::Light => {
                // Would need light theme variant
            }
            ThemeMode::System => {
                // Detect system theme
            }
        }
    }

    pub fn system_theme() -> ThemeMode {
        // Detect system theme preference
        // For now, default to dark
        ThemeMode::Dark
    }
}

impl Default for ThemeManager {
    fn default() -> Self {
        Self::new()
    }
}

/// Color utilities
pub mod colors {
    use slint::Color;

    /// Convert hex string to Slint Color
    pub fn hex_to_color(hex: &str) -> Color {
        let hex = hex.trim_start_matches('#');
        let r = u8::from_str_radix(&hex[0..2], 16).unwrap_or(0);
        let g = u8::from_str_radix(&hex[2..4], 16).unwrap_or(0);
        let b = u8::from_str_radix(&hex[4..6], 16).unwrap_or(0);
        let a = if hex.len() == 8 {
            u8::from_str_radix(&hex[6..8], 16).unwrap_or(255)
        } else {
            255
        };
        Color::from_argb(a, r, g, b)
    }

    /// Convert Slint Color to hex string
    pub fn color_to_hex(color: Color) -> String {
        format!(
            "#{:02X}{:02X}{:02X}",
            color.red(),
            color.green(),
            color.blue()
        )
    }
}

#[cfg(test)]
mod tests {
    use super::colors::*;

    #[test]
    fn test_hex_to_color() {
        let color = hex_to_color("#FF0000");
        assert_eq!(color.red(), 255);
        assert_eq!(color.green(), 0);
        assert_eq!(color.blue(), 0);
        assert_eq!(color.alpha(), 255);
    }

    #[test]
    fn test_hex_to_color_with_alpha() {
        let color = hex_to_color("#FF000080");
        assert_eq!(color.red(), 255);
        assert_eq!(color.green(), 0);
        assert_eq!(color.blue(), 0);
        assert_eq!(color.alpha(), 128);
    }
}
