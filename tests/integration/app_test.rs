//! Integration tests for the streaming platform

use crate::core::{AppState, Screen};
use crate::models::{Category, MediaItem, MediaType, User};
use crate::core::errors::AppResult;

#[cfg(test)]
mod app_integration_tests {
    use super::*;

    #[tokio::test]
    async fn test_full_auth_flow() {
        let state = AppState::new();
        
        // Initial state - not authenticated
        assert!(!state.is_authenticated());
        assert_eq!(state.current_screen(), Screen::Login);
        
        // Simulate login
        let session = crate::core::state::UserSession {
            uid: "test-uid".to_string(),
            email: "test@example.com".to_string(),
            display_name: "Test User".to_string(),
            photo_url: None,
            access_token: "access-token".to_string(),
            refresh_token: "refresh-token".to_string(),
            id_token: "id-token".to_string(),
            expires_at: chrono::Utc::now().timestamp() + 3600,
            is_anonymous: false,
        };
        
        state.set_user_session(session);
        
        // Should be authenticated now
        assert!(state.is_authenticated());
        assert_eq!(state.current_user().unwrap().email, "test@example.com");
        
        // Navigate to home
        state.set_screen(Screen::Home);
        assert_eq!(state.current_screen(), Screen::Home);
        
        // Logout
        state.clear_user_session();
        assert!(!state.is_authenticated());
    }

    #[tokio::test]
    async fn test_category_management() {
        let state = AppState::new();
        
        let categories = vec![
            Category::new("movies".to_string(), "Películas".to_string(), "Todas las películas".to_string()),
            Category::new("series".to_string(), "Series".to_string(), "Todas las series".to_string()),
            Category::new("anime".to_string(), "Anime".to_string(), "Series de anime".to_string()),
        ];
        
        state.set_categories(categories.clone());
        
        // Test active categories
        let active = state.active_categories();
        assert_eq!(active.len(), 3);
        
        // Test featured categories
        let mut featured_cat = categories[0].clone();
        featured_cat.is_featured = true;
        state.set_categories(vec![featured_cat.clone()]);
        
        let featured = state.featured_categories();
        assert_eq!(featured.len(), 1);
        assert_eq!(featured[0].id, "movies");
    }

    #[tokio::test]
    async fn test_media_item_management() {
        let state = AppState::new();
        
        let media_items = vec![
            MediaItem::new_movie("1".to_string(), "Movie 1".to_string(), "Description 1".to_string()),
            MediaItem::new_series("2".to_string(), "Series 1".to_string(), "Description 2".to_string()),
        ];
        
        state.set_featured_content(media_items.clone());
        
        let featured = state.featured_content();
        assert_eq!(featured.len(), 2);
        assert_eq!(featured[0].title, "Movie 1");
        assert_eq!(featured[1].media_type, MediaType::Series);
    }

    #[tokio::test]
    async fn test_continue_watching() {
        let state = AppState::new();
        
        let media = MediaItem::new_movie("1".to_string(), "Movie 1".to_string(), "Desc".to_string());
        state.add_to_continue_watching(media.clone());
        
        let cw = state.continue_watching();
        assert_eq!(cw.len(), 1);
        assert_eq!(cw[0].id, "1");
        
        // Adding same item again should update position
        state.add_to_continue_watching(media);
        let cw = state.continue_watching();
        assert_eq!(cw.len(), 1); // Should not duplicate
    }

    #[tokio::test]
    async fn test_my_list() {
        let state = AppState::new();
        
        let media = MediaItem::new_movie("1".to_string(), "Movie 1".to_string(), "Desc".to_string());
        
        state.add_to_my_list(media.clone());
        assert!(state.is_in_my_list("1"));
        
        state.add_to_my_list(media);
        assert!(state.is_in_my_list("1"));
        
        let my_list = state.my_list();
        assert_eq!(my_list.len(), 1);
        
        state.remove_from_my_list("1");
        assert!(!state.is_in_my_list("1"));
        assert_eq!(state.my_list().len(), 0);
    }

    #[tokio::test]
    async fn test_history() {
        let state = AppState::new();
        
        let media = MediaItem::new_movie("1".to_string(), "Movie 1".to_string(), "Desc".to_string());
        state.add_to_history(media.clone());
        
        let history = state.history();
        assert_eq!(history.len(), 1);
        assert_eq!(history[0].id, "1");
        
        // Adding same item again should update position
        state.add_to_history(media);
        let history = state.history();
        assert_eq!(history.len(), 1);
    }

    #[tokio::test]
    async fn test_ui_state() {
        let state = AppState::new();
        
        // Test sidebar
        assert!(state.ui_state().sidebar_open);
        state.set_sidebar_open(false);
        assert!(!state.ui_state().sidebar_open);
        
        // Test search
        state.set_search_query("test query".to_string());
        assert_eq!(state.ui_state().search_query, "test query");
        
        // Test theme
        assert_eq!(state.ui_state().theme_mode, crate::core::ThemeMode::Dark);
        state.set_theme_mode(crate::core::ThemeMode::Light);
        assert_eq!(state.ui_state().theme_mode, crate::core::ThemeMode::Light);
        
        // Test selected category
        state.set_selected_category(Some("movies".to_string()));
        assert_eq!(state.ui_state().selected_category, Some("movies".to_string()));
        
        state.set_selected_category(None);
        assert_eq!(state.ui_state().selected_category, None);
    }

    #[tokio::test]
    async fn test_playback_state() {
        let state = AppState::new();
        
        state.set_current_media(Some("media-1".to_string()));
        state.update_playback_position(5000, 10000);
        state.set_playing(true);
        state.set_volume(0.8);
        state.set_muted(false);
        state.set_playback_speed(1.5);
        state.set_subtitle_track(Some(0));
        state.set_audio_track(Some(1));
        state.set_fullscreen(true);
        
        let playback = state.playback_state();
        assert_eq!(playback.current_media_id, Some("media-1".to_string()));
        assert_eq!(playback.position, 5000);
        assert_eq!(playback.duration, 10000);
        assert!(playback.is_playing);
        assert_eq!(playback.volume, 0.8);
        assert!(!playback.is_muted);
        assert_eq!(playback.playback_speed, 1.5);
        assert_eq!(playback.selected_subtitle_track, Some(0));
        assert_eq!(playback.selected_audio_track, Some(1));
        assert!(playback.fullscreen);
    }
}

#[cfg(test)]
mod error_handling_tests {
    use crate::core::errors::*;
    use crate::models::Category;

    #[test]
    fn test_app_error_conversions() {
        let io_err = std::io::Error::new(std::io::ErrorKind::NotFound, "file not found");
        let app_err: AppError = io_err.into();
        assert!(matches!(app_err, AppError::Io(_)));
        
        let json_err = serde_json::from_str::<Category>("invalid json").unwrap_err();
        let app_err: AppError = json_err.into();
        assert!(matches!(app_err, AppError::Serialization(_)));
    }

    #[test]
    fn test_auth_error_messages() {
        let err = AuthError::InvalidCredentials;
        assert_eq!(err.to_string(), "Invalid credentials");
        
        let err = AuthError::EmailAlreadyInUse;
        assert_eq!(err.to_string(), "Email already in use");
        
        let err = AuthError::WeakPassword;
        assert_eq!(err.to_string(), "Weak password");
    }

    #[test]
    fn test_streaming_error_messages() {
        let err = StreamingError::GStreamerInit("init failed".to_string());
        assert_eq!(err.to_string(), "GStreamer initialization failed: init failed");
        
        let err = StreamingError::SourceNotFound("video.mp4".to_string());
        assert_eq!(err.to_string(), "Media source not found: video.mp4");
        
        let err = StreamingError::UnsupportedFormat("xyz".to_string());
        assert_eq!(err.to_string(), "Unsupported media format: xyz");
    }

    #[test]
    fn test_network_error_conversions() {
        let reqwest_err = reqwest::Error::from(std::io::Error::new(std::io::ErrorKind::TimedOut, "timeout"));
        let net_err: NetworkError = reqwest_err.into();
        assert!(matches!(net_err, NetworkError::Timeout));
    }
}

#[cfg(test)]
mod config_tests {
    use crate::core::config::AppConfig;
    use std::collections::HashMap;

    #[test]
    fn test_default_config() {
        let config = AppConfig::default();
        
        assert_eq!(config.app.name, "Streaming Platform");
        assert_eq!(config.window.width, 1280);
        assert_eq!(config.window.height, 720);
        assert_eq!(config.player.default_volume, 0.8);
    }

    #[test]
    fn test_config_merge() {
        let mut config = AppConfig::default();
        
        let mut other = AppConfig::default();
        other.window.width = 1920;
        other.window.height = 1080;
        other.player.default_volume = 0.5;
        
        config = config.merge(other);
        
        assert_eq!(config.window.width, 1920);
        assert_eq!(config.window.height, 1080);
        assert_eq!(config.player.default_volume, 0.5);
    }

    #[test]
    fn test_log_level_conversion() {
        use crate::core::config::LogLevel;
        use tracing::Level;
        
        assert_eq!(Level::from(LogLevel::Trace), Level::TRACE);
        assert_eq!(Level::from(LogLevel::Debug), Level::DEBUG);
        assert_eq!(Level::from(LogLevel::Info), Level::INFO);
        assert_eq!(Level::from(LogLevel::Warn), Level::WARN);
        assert_eq!(Level::from(LogLevel::Error), Level::ERROR);
    }
}