//! Streaming module - GStreamer-based media player with full integration

pub mod audio_tracks;
pub mod gstreamer_integration;
pub mod playback;
pub mod subtitles;

use crate::core::errors::{AppError, StreamingError};
use crate::core::{AppResult, AppState};
use crate::models::{AudioTrack, MediaItem, SubtitleTrack};
use crate::streaming::gstreamer_integration::{GstPlayer, PlayerEvent, VideoSink};
use std::sync::{Arc, Weak};
use std::time::Duration;
use tokio::sync::{mpsc, Mutex as TokioMutex, RwLock};
use tracing::{debug, error, info, warn};

/// Streaming service for media playback with full GStreamer integration
pub struct StreamingService {
    state: &'static AppState,
    player: Arc<TokioMutex<Option<GstPlayer>>>,
    event_sender: Arc<TokioMutex<Option<mpsc::UnboundedSender<PlayerEvent>>>>,
    event_receiver: Arc<TokioMutex<Option<mpsc::UnboundedReceiver<PlayerEvent>>>>,
    position_update_task: Arc<TokioMutex<Option<tokio::task::JoinHandle<()>>>>,
    pending_seek: Arc<TokioMutex<Option<u64>>>,
}

impl StreamingService {
    pub fn new(state: &'static AppState) -> AppResult<Self> {
        // Initialize GStreamer
        gstreamer::init()
            .map_err(|e| AppError::Streaming(StreamingError::GStreamerInit(e.to_string())))?;

        let (tx, rx) = mpsc::unbounded_channel();

        Ok(Self {
            state,
            player: Arc::new(TokioMutex::new(None)),
            event_sender: Arc::new(TokioMutex::new(Some(tx))),
            event_receiver: Arc::new(TokioMutex::new(Some(rx))),
            position_update_task: Arc::new(TokioMutex::new(None)),
            pending_seek: Arc::new(TokioMutex::new(None)),
        })
    }

    /// Initialize the event processing loop
    pub async fn initialize_event_loop(&self) -> AppResult<()> {
        let mut receiver = self.event_receiver.lock().await.take();
        let state = self.state;
        let player_arc = self.player.clone();
        let pending_seek = self.pending_seek.clone();

        if let Some(mut receiver) = receiver {
            tokio::spawn(async move {
                while let Some(event) = receiver.recv().await {
                    Self::handle_player_event(event, state, &player_arc, &pending_seek).await;
                }
            });
        }

        Ok(())
    }

    async fn handle_player_event(
        event: PlayerEvent,
        state: &'static AppState,
        player_arc: &Arc<TokioMutex<Option<gstreamer_integration::GstPlayer>>>,
        pending_seek: &Arc<TokioMutex<Option<u64>>>,
    ) {
        match event {
            PlayerEvent::PositionUpdated { position, duration } => {
                state.update_playback_position(position, duration);
            }
            PlayerEvent::DurationChanged { duration } => {
                let current = state.playback_state().position;
                state.update_playback_position(current, duration);
            }
            PlayerEvent::StateChanged { playing } => {
                state.set_playing(playing);
            }
            PlayerEvent::Error { message } => {
                error!("GStreamer error: {}", message);
                state.set_error(Some(format!("Error de reproducción: {}", message)));
                state.set_playing(false);
            }
            PlayerEvent::EndOfStream => {
                info!("End of stream reached");
                state.set_playing(false);
                state.set_current_media(None);
            }
            PlayerEvent::Buffering { percent } => {
                if percent < 100 {
                    state.set_loading(true);
                } else {
                    state.set_loading(false);
                }
            }
            PlayerEvent::StreamsAvailable {
                subtitle_tracks,
                audio_tracks,
            } => {
                // Update available tracks in state
                // This would require adding methods to AppState
            }
            PlayerEvent::VideoSinkReady { sink } => {
                // Video sink is ready, can be connected to UI
                debug!("Video sink ready for UI integration");
            }
        }
    }

    /// Load and play media
    pub async fn play_media(&self, media: &MediaItem) -> AppResult<()> {
        let video_url = media.video_url.as_ref().ok_or_else(|| {
            AppError::Streaming(StreamingError::SourceNotFound("No video URL".to_string()))
        })?;

        // Stop any existing player
        self.stop().await?;

        // Create new player with event sender
        let event_sender = self.event_sender.lock().await.as_ref().cloned();
        let gst_player = GstPlayer::new(video_url, event_sender)?;

        // Store subtitle and audio track info from media
        // (In real implementation, these would come from GStreamer discovery)

        // Set up video sink callback
        // The UI will provide the window handle

        {
            let mut player_lock = self.player.lock().await;
            *player_lock = Some(gst_player);
        }

        // Start playback
        self.resume().await?;

        self.state.set_current_media(Some(media.id.clone()));
        self.state.set_playing(true);
        self.state.set_loading(false);

        // Start position update task
        self.start_position_updates().await;

        Ok(())
    }

    /// Start periodic position updates
    async fn start_position_updates(&self) {
        let player_arc = self.player.clone();
        let state = self.state;
        let pending_seek = self.pending_seek.clone();

        let handle = tokio::spawn(async move {
            let mut interval = tokio::time::interval(Duration::from_millis(500));

            loop {
                interval.tick().await;

                let player_guard = player_arc.lock().await;
                if let Some(player) = player_guard.as_ref() {
                    // Process pending seek if player has duration (ready for seek)
                    if let Some(seek_pos) = pending_seek.lock().await.take() {
                        if player.duration().is_some() {
                            debug!("Processing pending seek to {}ms", seek_pos);
                            let _ = player.seek(seek_pos);
                        } else {
                            // Player not ready yet, put it back
                            *pending_seek.lock().await = Some(seek_pos);
                        }
                    }

                    if let (Some(position), Some(duration)) =
                        (player.current_position(), player.duration())
                    {
                        state.update_playback_position(position, duration);
                    }

                    let playing = player.is_playing();
                    state.set_playing(playing);

                    if !playing {
                        // Check if ended naturally
                        if let Some(duration) = player.duration() {
                            if let Some(position) = player.current_position() {
                                if position >= duration {
                                    state.set_playing(false);
                                    state.set_current_media(None);
                                    break;
                                }
                            }
                        }
                    }
                } else {
                    break;
                }
            }
        });

        let mut task = self.position_update_task.lock().await;
        *task = Some(handle);
    }

    /// Stop position update task
    async fn stop_position_updates(&self) {
        let mut task = self.position_update_task.lock().await;
        if let Some(handle) = task.take() {
            handle.abort();
        }
    }

    /// Pause playback
    pub async fn pause(&self) -> AppResult<()> {
        let mut player = self.player.lock().await;
        if let Some(ref mut p) = *player {
            p.pause()?;
            self.state.set_playing(false);
        }
        Ok(())
    }

    /// Resume playback
    pub async fn resume(&self) -> AppResult<()> {
        let mut player = self.player.lock().await;
        if let Some(ref mut p) = *player {
            p.play()?;
            self.state.set_playing(true);
        }
        Ok(())
    }

    /// Seek to position (milliseconds)
    pub async fn seek(&self, position_ms: u64) -> AppResult<()> {
        // Store pending seek to handle after state change
        *self.pending_seek.lock().await = Some(position_ms);

        let mut player = self.player.lock().await;
        if let Some(ref mut p) = *player {
            p.seek(position_ms)?;
        }
        Ok(())
    }

    /// Set volume (0.0 - 1.0)
    pub async fn set_volume(&self, volume: f32) -> AppResult<()> {
        let mut player = self.player.lock().await;
        if let Some(ref mut p) = *player {
            p.set_volume(volume)?;
            self.state.set_volume(volume);
        }
        Ok(())
    }

    /// Toggle mute
    pub async fn toggle_mute(&self) -> AppResult<()> {
        let mut player = self.player.lock().await;
        if let Some(ref mut p) = *player {
            let muted = !self.state.playback_state().is_muted;
            p.set_mute(muted)?;
            self.state.set_muted(muted);
        }
        Ok(())
    }

    /// Set playback speed
    pub async fn set_speed(&self, speed: f32) -> AppResult<()> {
        let mut player = self.player.lock().await;
        if let Some(ref mut p) = *player {
            p.set_speed(speed)?;
            self.state.set_playback_speed(speed);
        }
        Ok(())
    }

    /// Select subtitle track
    pub async fn select_subtitle(&self, track_index: Option<usize>) -> AppResult<()> {
        let mut player = self.player.lock().await;
        if let Some(ref mut p) = *player {
            p.select_subtitle_track(track_index)?;
            self.state.set_subtitle_track(track_index);
        }
        Ok(())
    }

    /// Select audio track
    pub async fn select_audio(&self, track_index: Option<usize>) -> AppResult<()> {
        let mut player = self.player.lock().await;
        if let Some(ref mut p) = *player {
            p.select_audio_track(track_index)?;
            self.state.set_audio_track(track_index);
        }
        Ok(())
    }

    /// Toggle fullscreen - the UI handles the actual fullscreen, we just update state
    pub async fn toggle_fullscreen(&self) -> AppResult<()> {
        let fullscreen = !self.state.playback_state().fullscreen;
        self.state.set_fullscreen(fullscreen);
        Ok(())
    }

    /// Set video sink window handle (called from UI when video area is ready)
    pub async fn set_video_window_handle(
        &self,
        handle: gstreamer_video::VideoOverlayHandle,
    ) -> AppResult<()> {
        let mut player = self.player.lock().await;
        if let Some(ref mut p) = *player {
            p.set_video_window_handle(handle)?;
        }
        Ok(())
    }

    /// Stop playback and cleanup
    pub async fn stop(&self) -> AppResult<()> {
        self.stop_position_updates().await;

        let mut player = self.player.lock().await;
        if let Some(mut p) = player.take() {
            p.stop()?;
        }
        self.state.set_current_media(None);
        self.state.set_playing(false);
        self.state.set_loading(false);
        Ok(())
    }

    /// Get current playback state
    pub fn playback_state(&self) -> crate::core::state::PlaybackState {
        self.state.playback_state()
    }

    /// Get available subtitle tracks from GStreamer
    pub async fn subtitle_tracks(&self) -> Vec<SubtitleTrack> {
        let player = self.player.lock().await;
        player
            .as_ref()
            .map(|p| p.subtitle_tracks())
            .unwrap_or_default()
    }

    /// Get available audio tracks from GStreamer
    pub async fn audio_tracks(&self) -> Vec<AudioTrack> {
        let player = self.player.lock().await;
        player
            .as_ref()
            .map(|p| p.audio_tracks())
            .unwrap_or_default()
    }

    /// Get current position
    pub async fn current_position(&self) -> u64 {
        let player = self.player.lock().await;
        player
            .as_ref()
            .and_then(|p| p.current_position())
            .unwrap_or(0)
    }

    /// Get duration
    pub async fn duration(&self) -> u64 {
        let player = self.player.lock().await;
        player.as_ref().and_then(|p| p.duration()).unwrap_or(0)
    }

    /// Check if playing
    pub async fn is_playing(&self) -> bool {
        let player = self.player.lock().await;
        player.as_ref().map(|p| p.is_playing()).unwrap_or(false)
    }

    /// Set playback position (for restoring from saved progress)
    pub async fn set_playback_position(&self, position_ms: u64) -> AppResult<()> {
        self.seek(position_ms).await
    }
}

use crate::streaming::gstreamer_integration::GstPlayer;
use crate::streaming::gstreamer_integration::PlayerEvent;
use gstreamer;
use gstreamer_video;
