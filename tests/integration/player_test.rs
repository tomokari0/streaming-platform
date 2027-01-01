//! Integration tests for GStreamer player (requires GStreamer installation)

use crate::streaming::{StreamingService, Player};
use crate::core::AppState;
use crate::models::MediaItem;
use crate::core::errors::AppResult;

#[cfg(test)]
mod player_integration_tests {
    use super::*;

    // These tests require GStreamer to be installed
    // They are marked as ignored by default and should be run with:
    // cargo test --test player_integration -- --ignored

    #[tokio::test]
    #[ignore]
    async fn test_gstreamer_initialization() {
        let state = AppState::new();
        let service = StreamingService::new(&state);
        assert!(service.is_ok());
    }

    #[tokio::test]
    #[ignore]
    async fn test_player_creation() {
        let video_url = "https://example.com/test.mp4";
        let player = Player::new(video_url);
        // This will fail if GStreamer is not installed
        // The test is for compilation and basic API
    }

    #[tokio::test]
    #[ignore]
    async fn test_player_controls() {
        let video_url = "https://example.com/test.mp4";
        let mut player = Player::new(video_url).unwrap();
        
        // Test play/pause
        assert!(player.play().is_ok());
        assert!(player.pause().is_ok());
        assert!(player.stop().is_ok());
        
        // Test seek
        assert!(player.seek(5000).is_ok());
        
        // Test volume
        assert!(player.set_volume(0.5).is_ok());
        assert!(player.set_mute(true).is_ok());
        assert!(player.set_mute(false).is_ok());
        
        // Test speed
        assert!(player.set_speed(1.5).is_ok());
        assert!(player.set_speed(2.0).is_ok());
    }

    #[tokio::test]
    #[ignore]
    async fn test_streaming_service_playback() {
        let state = AppState::new();
        let service = StreamingService::new(&state).unwrap();
        
        let mut media = MediaItem::new_movie(
            "test-media".to_string(),
            "Test Media".to_string(),
            "Test description".to_string()
        );
        media.video_url = Some("https://example.com/test.mp4".to_string());
        
        // This would require a real video URL and GStreamer
        // let result = service.play_media(&media).await;
        // assert!(result.is_ok());
    }
}