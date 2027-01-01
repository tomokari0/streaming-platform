//! Player screen controller

use crate::core::{AppResult, AppState, PlaybackState};
use crate::models::MediaItem;
use crate::ui::screens::ScreenController;

pub struct PlayerScreenController {
    base: super::BaseScreenController,
    current_media_id: Option<String>,
    media_item: Option<MediaItem>,
}

impl PlayerScreenController {
    pub fn new() -> Self {
        Self {
            base: super::BaseScreenController::new(crate::core::Screen::Player {
                media_id: String::new(),
            }),
            current_media_id: None,
            media_item: None,
        }
    }

    pub fn load_media(&mut self, media: MediaItem, state: &AppState) {
        self.current_media_id = Some(media.id.clone());
        self.media_item = Some(media.clone());

        state.set_current_media(Some(media.id));
        state.set_screen(crate::core::Screen::Player { media_id: media.id });
    }

    pub fn play(&self, state: &AppState) {
        state.set_playing(true);
    }

    pub fn pause(&self, state: &AppState) {
        state.set_playing(false);
    }

    pub fn seek(&self, state: &AppState, position_ms: u64) {
        let duration = state.playback_state().duration;
        state.update_playback_position(position_ms, duration);
    }

    pub fn set_volume(&self, state: &AppState, volume: f32) {
        state.set_volume(volume);
    }

    pub fn toggle_mute(&self, state: &AppState) {
        let muted = !state.playback_state().is_muted;
        state.set_muted(muted);
    }

    pub fn set_speed(&self, state: &AppState, speed: f32) {
        state.set_playback_speed(speed);
    }

    pub fn set_subtitle_track(&self, state: &AppState, track_index: Option<usize>) {
        state.set_subtitle_track(track_index);
    }

    pub fn set_audio_track(&self, state: &AppState, track_index: Option<usize>) {
        state.set_audio_track(track_index);
    }

    pub fn toggle_fullscreen(&self, state: &AppState) {
        let fullscreen = !state.playback_state().fullscreen;
        state.set_fullscreen(fullscreen);
    }

    pub fn update_position(&self, state: &AppState, position_ms: u64, duration_ms: u64) {
        state.update_playback_position(position_ms, duration_ms);
    }

    pub fn available_subtitles(&self) -> Vec<&crate::models::SubtitleTrack> {
        self.media_item
            .as_ref()
            .map(|m| m.subtitles.iter().collect())
            .unwrap_or_default()
    }

    pub fn available_audio_tracks(&self) -> Vec<&crate::models::AudioTrack> {
        self.media_item
            .as_ref()
            .map(|m| m.audio_tracks.iter().collect())
            .unwrap_or_default()
    }
}

impl ScreenController for PlayerScreenController {
    fn screen_type(&self) -> crate::core::Screen {
        self.base.screen_type()
    }

    fn on_enter(&mut self, state: &AppState) -> AppResult<()> {
        tracing::info!("Entering Player screen");

        if let crate::core::Screen::Player { media_id } = state.current_screen() {
            self.current_media_id = Some(media_id);
        }

        Ok(())
    }

    fn on_exit(&mut self, state: &AppState) -> AppResult<()> {
        tracing::info!("Exiting Player screen");

        // Save playback position
        if let Some(media_id) = &self.current_media_id {
            let playback = state.playback_state();
            if playback.position > 0 && playback.duration > 0 {
                // Save to history/Firestore
                tracing::debug!(
                    "Save position: {}ms / {}ms",
                    playback.position,
                    playback.duration
                );
            }
        }

        state.set_current_media(None);
        state.set_playing(false);

        Ok(())
    }

    fn update(&mut self, state: &AppState) -> AppResult<()> {
        let playback = state.playback_state();

        tracing::trace!(
            "Player update: pos={}ms dur={}ms vol={} playing={} speed={}x",
            playback.position,
            playback.duration,
            playback.volume,
            playback.is_playing,
            playback.playback_speed
        );

        Ok(())
    }
}

impl Default for PlayerScreenController {
    fn default() -> Self {
        Self::new()
    }
}
