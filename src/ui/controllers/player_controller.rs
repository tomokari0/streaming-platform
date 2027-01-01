//! Player Controller - Handles media playback logic with real GStreamer integration

use crate::core::{AppResult, AppState};
use crate::models::{AudioTrack, MediaItem, SubtitleTrack};
use crate::streaming::StreamingService;
use crate::ui::toast_controller::ToastController;
use std::sync::Arc;
use tracing::{debug, error, info, warn};

pub struct PlayerController {
    state: &'static AppState,
    streaming_service: Arc<StreamingService>,
    toast: Arc<ToastController>,
    current_media: parking_lot::Mutex<Option<MediaItem>>,
}

impl PlayerController {
    pub fn new(state: &'static AppState, streaming_service: Arc<StreamingService>) -> Self {
        Self {
            state,
            streaming_service,
            toast: Arc::new(ToastController::new(state)),
            current_media: parking_lot::Mutex::new(None),
        }
    }

    pub async fn setup_callbacks(&self) -> AppResult<()> {
        info!("Setting up player controller callbacks");

        // Initialize the event loop in streaming service
        if let Err(e) = self.streaming_service.initialize_event_loop().await {
            error!("Failed to initialize player event loop: {}", e);
        }

        Ok(())
    }

    /// Load and play media
    pub async fn load_media(&self, media: MediaItem) -> AppResult<()> {
        info!("Loading media for playback: {} ({})", media.title, media.id);

        *self.current_media.lock() = Some(media.clone());

        self.state.set_current_media(Some(media.id.clone()));
        self.state.set_playing(false);
        self.state.set_loading(true);
        self.state.update_playback_position(0, 0);

        // Set available tracks from media metadata
        let subtitle_count = media.subtitles.len();
        let audio_count = media.audio_tracks.len();

        self.state
            .set_subtitle_track(if subtitle_count > 0 { Some(0) } else { None });
        self.state
            .set_audio_track(if audio_count > 0 { Some(0) } else { None });

        // Start playback
        match self.streaming_service.play_media(&media).await {
            Ok(_) => {
                info!("Playback started for: {}", media.title);
                self.toast
                    .show(&format!("Reproduciendo: {}", media.title), "info")
                    .await;
            }
            Err(e) => {
                error!("Failed to start playback: {}", e);
                self.state.set_playing(false);
                self.state.set_loading(false);

                let error_msg = format!("Error al reproducir: {}", e);
                self.state.set_error(Some(error_msg.clone()));
                self.toast.show(&error_msg, "error").await;

                return Err(e);
            }
        }

        Ok(())
    }

    /// Toggle play/pause
    pub async fn toggle_play_pause(&self) -> AppResult<()> {
        let is_playing = self.streaming_service.is_playing().await;

        if is_playing {
            if let Err(e) = self.streaming_service.pause().await {
                error!("Failed to pause: {}", e);
                self.toast.show("Error al pausar", "error").await;
            } else {
                self.toast.show("Pausado", "info").await;
            }
        } else {
            if let Err(e) = self.streaming_service.resume().await {
                error!("Failed to resume: {}", e);
                self.toast.show("Error al reanudar", "error").await;
            } else {
                self.toast.show("Reproduciendo", "info").await;
            }
        }

        Ok(())
    }

    /// Seek to position (percentage 0.0 - 1.0)
    pub async fn seek(&self, position_percent: f32) -> AppResult<()> {
        let duration = self.streaming_service.duration().await;
        if duration == 0 {
            return Ok(());
        }

        let position_ms = (duration as f32 * position_percent.clamp(0.0, 1.0)) as u64;

        if let Err(e) = self.streaming_service.seek(position_ms).await {
            error!("Failed to seek: {}", e);
            self.toast.show("Error al buscar", "error").await;
        } else {
            self.state.update_playback_position(position_ms, duration);
            debug!("Seeked to {}%", position_percent * 100.0);
        }

        Ok(())
    }

    /// Seek to absolute position (milliseconds)
    pub async fn seek_to(&self, position_ms: u64) -> AppResult<()> {
        if let Err(e) = self.streaming_service.seek(position_ms).await {
            error!("Failed to seek: {}", e);
            self.toast.show("Error al buscar", "error").await;
        }
        Ok(())
    }

    /// Set volume
    pub async fn set_volume(&self, volume: f32) -> AppResult<()> {
        let volume = volume.clamp(0.0, 1.0);

        if let Err(e) = self.streaming_service.set_volume(volume).await {
            error!("Failed to set volume: {}", e);
        } else {
            self.state.set_volume(volume);
        }

        Ok(())
    }

    /// Toggle mute
    pub async fn toggle_mute(&self) -> AppResult<()> {
        if let Err(e) = self.streaming_service.toggle_mute().await {
            error!("Failed to toggle mute: {}", e);
        }

        Ok(())
    }

    /// Set playback speed
    pub async fn set_speed(&self, speed: f32) -> AppResult<()> {
        let speed = speed.clamp(0.25, 4.0);

        if let Err(e) = self.streaming_service.set_speed(speed).await {
            error!("Failed to set speed: {}", e);
        } else {
            self.state.set_playback_speed(speed);
        }

        Ok(())
    }

    /// Set subtitle track
    pub async fn set_subtitle_track(&self, track_index: Option<usize>) -> AppResult<()> {
        if let Err(e) = self.streaming_service.select_subtitle(track_index).await {
            error!("Failed to set subtitle track: {}", e);
        } else {
            self.state.set_subtitle_track(track_index);
            if let Some(idx) = track_index {
                self.toast
                    .show(&format!("Subtítulos: pista {}", idx + 1), "info")
                    .await;
            } else {
                self.toast.show("Subtítulos desactivados", "info").await;
            }
        }

        Ok(())
    }

    /// Set audio track
    pub async fn set_audio_track(&self, track_index: Option<usize>) -> AppResult<()> {
        if let Err(e) = self.streaming_service.select_audio(track_index).await {
            error!("Failed to set audio track: {}", e);
        } else {
            self.state.set_audio_track(track_index);
            if let Some(idx) = track_index {
                self.toast
                    .show(&format!("Audio: pista {}", idx + 1), "info")
                    .await;
            }
        }

        Ok(())
    }

    /// Toggle fullscreen
    pub async fn toggle_fullscreen(&self) -> AppResult<()> {
        if let Err(e) = self.streaming_service.toggle_fullscreen().await {
            error!("Failed to toggle fullscreen: {}", e);
        }

        Ok(())
    }

    /// Set video window handle (called from UI when video area is ready)
    pub async fn set_video_window_handle(
        &self,
        handle: gstreamer_video::VideoOverlayHandle,
    ) -> AppResult<()> {
        if let Err(e) = self.streaming_service.set_video_window_handle(handle).await {
            error!("Failed to set video window handle: {}", e);
            self.toast
                .show("Error al configurar área de video", "error")
                .await;
            return Err(e);
        }
        Ok(())
    }

    /// Get available subtitle tracks
    pub async fn get_subtitle_tracks(&self) -> Vec<SubtitleTrack> {
        self.streaming_service.subtitle_tracks().await
    }

    /// Get available audio tracks
    pub async fn get_audio_tracks(&self) -> Vec<AudioTrack> {
        self.streaming_service.audio_tracks().await
    }

    /// Get current playback state
    pub fn get_playback_state(&self) -> crate::core::state::PlaybackState {
        self.state.playback_state()
    }

    /// Resume playback from saved position
    pub async fn resume_from_saved(&self, position_ms: u64) -> AppResult<()> {
        if let Err(e) = self
            .streaming_service
            .set_playback_position(position_ms)
            .await
        {
            error!("Failed to restore position: {}", e);
            self.toast
                .show("No se pudo restaurar la posición", "warning")
                .await;
            return Err(e);
        }
        Ok(())
    }

    /// Cleanup on exit
    pub async fn cleanup(&self) -> AppResult<()> {
        if let Err(e) = self.streaming_service.stop().await {
            warn!("Error stopping playback: {}", e);
        }
        Ok(())
    }
}

use gstreamer_video;
