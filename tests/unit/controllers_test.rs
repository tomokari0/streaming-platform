//! Unit tests for UI controllers

use crate::core::{AppState, Screen};
use crate::ui::controllers::navigation_controller::NavigationController;
use crate::ui::controllers::toast_controller::ToastController;

#[cfg(test)]
mod navigation_tests {
    use super::*;

    #[tokio::test]
    async fn test_navigation_controller_creation() {
        let state = AppState::new();
        let nav = NavigationController::new(&state);
        
        assert_eq!(nav.current_screen(), Screen::Login);
    }

    #[tokio::test]
    async fn test_navigation_requires_auth() {
        let state = AppState::new();
        let nav = NavigationController::new(&state);
        
        // Home requires auth
        assert!(nav.requires_auth(&Screen::Home));
        assert!(nav.requires_auth(&Screen::Browse));
        assert!(nav.requires_auth(&Screen::Profile));
        
        // Login doesn't require auth
        assert!(!nav.requires_auth(&Screen::Login));
        assert!(!nav.requires_auth(&Screen::Register));
    }

    #[tokio::test]
    async fn test_navigation_stack() {
        let state = AppState::new();
        let nav = NavigationController::new(&state);
        
        nav.navigate(Screen::Home).await.unwrap();
        nav.navigate(Screen::Browse).await.unwrap();
        
        // Stack should have previous screens
        // Note: This test would need access to internal stack
    }
}

#[cfg(test)]
mod toast_tests {
    use super::*;

    #[tokio::test]
    async fn test_toast_controller_creation() {
        let state = AppState::new();
        let toast = ToastController::new(&state);
        
        toast.show("Test message", "info").await;
        
        let pending = toast.get_pending().await;
        assert_eq!(pending.len(), 1);
        assert_eq!(pending[0].message, "Test message");
        assert_eq!(pending[0].toast_type, "info");
    }

    #[tokio::test]
    async fn test_toast_types() {
        let state = AppState::new();
        let toast = ToastController::new(&state);
        
        toast.info("Info message").await;
        toast.success("Success message").await;
        toast.warning("Warning message").await;
        toast.error("Error message").await;
        
        let pending = toast.get_pending().await;
        assert_eq!(pending.len(), 4);
        assert_eq!(pending[0].toast_type, "info");
        assert_eq!(pending[1].toast_type, "success");
        assert_eq!(pending[2].toast_type, "warning");
        assert_eq!(pending[3].toast_type, "error");
    }

    #[tokio::test]
    async fn test_toast_dismiss() {
        let state = AppState::new();
        let toast = ToastController::new(&state);
        
        toast.show("Test", "info").await;
        toast.dismiss().await;
        
        let pending = toast.get_pending().await;
        assert_eq!(pending.len(), 0);
    }
}

#[cfg(test)]
mod state_tests {
    use super::*;

    #[test]
    fn test_app_state_creation() {
        let state = AppState::new();
        
        assert!(!state.is_authenticated());
        assert_eq!(state.current_screen(), Screen::Login);
        assert!(state.user_session().is_none());
    }

    #[test]
    fn test_user_session_management() {
        let state = AppState::new();
        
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
        
        state.set_user_session(session.clone());
        
        assert!(state.is_authenticated());
        assert_eq!(state.current_user().unwrap().email, "test@example.com");
        
        state.clear_user_session();
        
        assert!(!state.is_authenticated());
        assert!(state.user_session().is_none());
    }

    #[test]
    fn test_categories_management() {
        let state = AppState::new();
        
        let categories = vec![
            crate::models::Category::new("cat1".to_string(), "Categoría 1".to_string(), "Desc 1".to_string()),
            crate::models::Category::new("cat2".to_string(), "Categoría 2".to_string(), "Desc 2".to_string()),
        ];
        
        state.set_categories(categories.clone());
        
        assert_eq!(state.categories().len(), 2);
        assert_eq!(state.active_categories().len(), 2);
        assert!(state.get_category("cat1").is_some());
        assert!(state.get_category("nonexistent").is_none());
    }

    #[test]
    fn test_playback_state() {
        let state = AppState::new();
        
        state.set_current_media(Some("media-1".to_string()));
        state.update_playback_position(5000, 10000);
        state.set_playing(true);
        state.set_volume(0.5);
        
        let playback = state.playback_state();
        assert_eq!(playback.current_media_id, Some("media-1".to_string()));
        assert_eq!(playback.position, 5000);
        assert_eq!(playback.duration, 10000);
        assert!(playback.is_playing);
        assert_eq!(playback.volume, 0.5);
    }
}

#[cfg(test)]
mod model_tests {
    use crate::models::*;

    #[test]
    fn test_media_item_creation() {
        let movie = MediaItem::new_movie("1".to_string(), "Test Movie".to_string(), "Desc".to_string());
        assert_eq!(movie.media_type, MediaType::Movie);
        assert_eq!(movie.title, "Test Movie");
        
        let series = MediaItem::new_series("2".to_string(), "Test Series".to_string(), "Desc".to_string());
        assert_eq!(series.media_type, MediaType::Series);
        
        let episode = MediaItem::new_episode("3".to_string(), "Pilot".to_string(), "Desc".to_string(), "series-1".to_string(), 1, 1);
        assert_eq!(episode.media_type, MediaType::Episode);
        assert_eq!(episode.series_id, Some("series-1".to_string()));
        assert_eq!(episode.season_number, Some(1));
        assert_eq!(episode.episode_number, Some(1));
    }

    #[test]
    fn test_media_item_display_title() {
        let movie = MediaItem::new_movie("1".to_string(), "Test Movie".to_string(), "Desc".to_string());
        assert_eq!(movie.display_title(), "Test Movie");
        
        let episode = MediaItem::new_episode("2".to_string(), "Pilot".to_string(), "Desc".to_string(), "series-1".to_string(), 2, 5);
        assert_eq!(episode.display_title(), "Pilot - S02E05");
    }

    #[test]
    fn test_formatted_duration() {
        let mut item = MediaItem::new_movie("1".to_string(), "Test".to_string(), "Desc".to_string());
        assert_eq!(item.formatted_duration(), None);
        
        item.duration_ms = Some(7200000); // 2 hours
        assert_eq!(item.formatted_duration(), Some("2h 0m".to_string()));
        
        item.duration_ms = Some(5400000); // 1.5 hours
        assert_eq!(item.formatted_duration(), Some("1h 30m".to_string()));
        
        item.duration_ms = Some(2700000); // 45 minutes
        assert_eq!(item.formatted_duration(), Some("45m".to_string()));
    }

    #[test]
    fn test_category_creation() {
        let cat = Category::new("test".to_string(), "Test Category".to_string(), "A test category".to_string());
        assert_eq!(cat.id, "test");
        assert_eq!(cat.name, "Test Category");
        assert!(cat.is_active);
        assert!(!cat.is_featured);
        assert_eq!(cat.order, 0);
    }

    #[test]
    fn test_playback_progress() {
        let progress = PlaybackProgress {
            user_id: "user1".to_string(),
            media_id: "media1".to_string(),
            position_ms: 500000,
            duration_ms: 1000000,
            completed: false,
            updated_at: chrono::Utc::now(),
        };
        
        assert_eq!(progress.progress_percent(), 50.0);
        assert!(!progress.is_near_end(10.0));
        assert!(progress.is_near_end(60.0));
    }
}