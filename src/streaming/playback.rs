//! Playback state management and persistence

use crate::core::errors::AppError;
use crate::core::{AppResult, AppState};
use crate::models::{MediaItem, PlaybackProgress};
use crate::streaming::StreamingService;
use chrono::{DateTime, Utc};
use reqwest;
use serde::{Deserialize, Serialize};
use serde_json;
use std::collections::HashMap;
use std::sync::Arc;
use tokio::sync::Mutex;
use tracing::{debug, info, warn};

/// Playback service for managing playback state and persistence
pub struct PlaybackService {
    state: &'static AppState,
    streaming_service: Option<Arc<StreamingService>>,
    // Persistent storage would be injected here
    local_history: Arc<Mutex<HashMap<String, PlaybackProgress>>>, // media_id -> progress
    auto_save_interval: Duration,
    save_task: Arc<Mutex<Option<tokio::task::JoinHandle<()>>>>,
}

impl PlaybackService {
    pub fn new(state: &'static AppState) -> Self {
        Self {
            state,
            streaming_service: None,
            local_history: Arc::new(Mutex::new(HashMap::new())),
            auto_save_interval: Duration::from_secs(10), // Save every 10 seconds
            save_task: Arc::new(Mutex::new(None)),
        }
    }

    pub fn with_streaming_service(
        mut self,
        streaming: Arc<crate::streaming::StreamingService>,
    ) -> Self {
        self.streaming_service = Some(streaming);
        self
    }

    /// Save playback position for current media
    pub fn save_position(&self, position_ms: u64, duration_ms: u64) {
        self.state
            .update_playback_position(position_ms, duration_ms);
    }

    /// Get current playback state
    pub fn get_state(&self) -> crate::core::state::PlaybackState {
        self.state.playback_state()
    }

    /// Create progress record for Firestore/local storage
    pub fn create_progress_record(&self, user_id: &str, media: &MediaItem) -> PlaybackProgress {
        let state = self.state.playback_state();
        PlaybackProgress {
            user_id: user_id.to_string(),
            media_id: media.id.clone(),
            position_ms: state.position,
            duration_ms: state.duration,
            completed: state.position > 0
                && state.duration > 0
                && (state.position as f32 / state.duration as f32) > 0.9,
            updated_at: Utc::now(),
        }
    }

    /// Restore playback position from saved progress
    pub async fn restore_position(&self, progress: &PlaybackProgress) -> AppResult<()> {
        self.state
            .update_playback_position(progress.position_ms, progress.duration_ms);

        // If streaming service is available, seek to position
        // This would be called when starting playback
        Ok(())
    }

    /// Start auto-save task
    pub fn start_auto_save(&self, streaming_service: Arc<crate::streaming::StreamingService>) {
        let state = self.state;
        let interval = self.auto_save_interval;
        let local_history = self.local_history.clone();

        let handle = tokio::spawn(async move {
            let mut interval = tokio::time::interval(interval);

            loop {
                interval.tick().await;

                let playback = state.playback_state();
                if playback.is_playing && playback.duration > 0 && playback.position > 0 {
                    debug!(
                        "Auto-saving position: {}ms / {}ms",
                        playback.position, playback.duration
                    );
                    // Save to local history
                    if let Some(media_id) = playback.current_media_id {
                        let progress = PlaybackProgress {
                            user_id: "local".to_string(), // Would be actual user ID
                            media_id,
                            position_ms: playback.position,
                            duration_ms: playback.duration,
                            completed: false,
                            updated_at: Utc::now(),
                        };
                        // Save to local history
                        let mut history = local_history.lock().await;
                        history.insert(
                            media_id.to_string(),
                            PlaybackProgress {
                                user_id: "local".to_string(),
                                media_id: media_id.to_string(),
                                position_ms: playback.position,
                                duration_ms: playback.duration,
                                completed: false,
                                updated_at: Utc::now(),
                            },
                        );
                    }
                }
            }
        });

        // Store handle for cancellation
        let mut task = self.save_task.lock().await;
        *task = Some(handle);
    }

    /// Stop auto-save
    pub async fn stop_auto_save(&self) {
        let mut task = self.save_task.lock().await;
        if let Some(handle) = task.take() {
            handle.abort();
        }
    }

    /// Save progress to local history
    pub async fn save_to_history(&self, media_id: &str, position_ms: u64, duration_ms: u64) {
        let mut history = self.local_history.lock().await;
        history.insert(
            media_id.to_string(),
            PlaybackProgress {
                user_id: "local".to_string(),
                media_id: media_id.to_string(),
                position_ms,
                duration_ms,
                completed: duration_ms > 0 && (position_ms as f32 / duration_ms as f32) > 0.9,
                updated_at: Utc::now(),
            },
        );
    }

    /// Get progress from local history
    pub async fn get_from_history(&self, media_id: &str) -> Option<PlaybackProgress> {
        let history = self.local_history.lock().await;
        history.get(media_id).cloned()
    }

    /// Clear history for a media
    pub async fn clear_history(&self, media_id: &str) {
        let mut history = self.local_history.lock().await;
        history.remove(media_id);
    }

    /// Get all history
    pub async fn get_all_history(&self) -> Vec<PlaybackProgress> {
        let history = self.local_history.lock().await;
        history.values().cloned().collect()
    }

    /// Sync with Firestore (when user is authenticated)
    pub async fn sync_with_firestore(
        &self,
        user_id: &str,
        access_token: &str,
        project_id: &str,
    ) -> AppResult<()> {
        let client = reqwest::Client::new();
        let base_url = format!(
            "https://firestore.googleapis.com/v1/projects/{}/databases/(default)/documents",
            project_id
        );

        // Get local history
        let history = self.get_all_history().await;

        for progress in history {
            // Only sync completed or significant progress (>10%)
            if progress.completed
                || (progress.duration_ms > 0
                    && (progress.position_ms as f32 / progress.duration_ms as f32) > 0.1)
            {
                let doc_id = format!("{}_{}", user_id, progress.media_id);
                let url = format!("{}/users/{}/playbackProgress/{}", base_url, user_id, doc_id);

                let payload = serde_json::json!({
                    "fields": {
                        "userId": {"stringValue": user_id},
                        "mediaId": {"stringValue": progress.media_id},
                        "positionMs": {"integerValue": progress.position_ms.to_string()},
                        "durationMs": {"integerValue": progress.duration_ms.to_string()},
                        "completed": {"booleanValue": progress.completed},
                        "updatedAt": {"timestampValue": progress.updated_at.to_rfc3339()}
                    }
                });

                let response = client
                    .patch(&url)
                    .bearer_auth(access_token)
                    .header("Content-Type", "application/json")
                    .json(&payload)
                    .send()
                    .await?;

                if !response.status().is_success() {
                    let error = response.text().await.unwrap_or_default();
                    tracing::warn!(
                        "Failed to sync progress for {}: {}",
                        progress.media_id,
                        error
                    );
                }
            }
        }

        Ok(())
    }

    /// Load progress from Firestore
    pub async fn load_from_firestore(
        &self,
        user_id: &str,
        access_token: &str,
        project_id: &str,
    ) -> AppResult<()> {
        let client = reqwest::Client::new();
        let url = format!(
            "https://firestore.googleapis.com/v1/projects/{}/databases/(default)/documents/users/{}/playbackProgress",
            project_id, user_id
        );

        let response = client.get(&url).bearer_auth(access_token).send().await?;

        if !response.status().is_success() {
            return Ok(()); // Silently fail on load
        }

        let data: serde_json::Value = response.json().await?;

        if let Some(documents) = data.get("documents").and_then(|d| d.as_array()) {
            for doc in documents {
                if let Some(fields) = doc.get("fields") {
                    let media_id = fields
                        .get("mediaId")
                        .and_then(|f| f.get("stringValue"))
                        .and_then(|s| s.as_str());
                    let position_ms = fields
                        .get("positionMs")
                        .and_then(|f| f.get("integerValue"))
                        .and_then(|s| s.parse::<u64>().ok());
                    let duration_ms = fields
                        .get("durationMs")
                        .and_then(|f| f.get("integerValue"))
                        .and_then(|s| s.parse::<u64>().ok());
                    let completed = fields
                        .get("completed")
                        .and_then(|f| f.get("booleanValue"))
                        .unwrap_or(false);
                    let updated_at = fields
                        .get("updatedAt")
                        .and_then(|f| f.get("timestampValue"))
                        .and_then(|s| chrono::DateTime::parse_from_rfc3339(s).ok())
                        .map(|dt| dt.with_timezone(&Utc));

                    if let (Some(media_id), Some(position_ms), Some(duration_ms)) =
                        (media_id, position_ms, duration_ms)
                    {
                        // Only restore if Firestore data is newer
                        if let Some(existing) = self.get_from_history(media_id).await {
                            if existing.updated_at < updated_at.unwrap_or(Utc::now()) {
                                self.save_to_history(media_id, position_ms, duration_ms)
                                    .await;
                            }
                        } else {
                            self.save_to_history(media_id, position_ms, duration_ms)
                                .await;
                        }
                    }
                }
            }
        }

        Ok(())
    }
}

/// Local playback history for "Continue Watching"
#[derive(Debug, Clone, Serialize, Deserialize, Default)]
pub struct LocalPlaybackHistory {
    entries: HashMap<String, PlaybackProgress>, // media_id -> progress
}

impl LocalPlaybackHistory {
    pub fn new() -> Self {
        Self::default()
    }

    pub fn add(&mut self, progress: PlaybackProgress) {
        self.entries.insert(progress.media_id.clone(), progress);
    }

    pub fn get(&self, media_id: &str) -> Option<&PlaybackProgress> {
        self.entries.get(media_id)
    }

    pub fn remove(&mut self, media_id: &str) {
        self.entries.remove(media_id);
    }

    pub fn clear(&mut self) {
        self.entries.clear();
    }

    pub fn all(&self) -> Vec<PlaybackProgress> {
        let mut entries: Vec<_> = self.entries.values().cloned().collect();
        entries.sort_by(|a, b| b.updated_at.cmp(&a.updated_at));
        entries
    }

    pub fn recent(&self, limit: usize) -> Vec<PlaybackProgress> {
        self.all().into_iter().take(limit).collect()
    }
}

/// Playback settings
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct PlaybackSettings {
    pub default_volume: f32,
    pub remember_position: bool,
    pub autoplay_next: bool,
    pub subtitle_font_size: u32,
    pub subtitle_color: String,
    pub subtitle_outline: bool,
    pub subtitle_background: String,
    pub preferred_audio_languages: Vec<String>,
    pub preferred_subtitle_languages: Vec<String>,
    pub hardware_acceleration: bool,
    pub preferred_hw_accel: String, // "auto", "vaapi", "nvdec", "d3d11va", "none"
}

impl Default for PlaybackSettings {
    fn default() -> Self {
        Self {
            default_volume: 0.8,
            remember_position: true,
            autoplay_next: false,
            subtitle_font_size: 18,
            subtitle_color: "#FFFFFF".to_string(),
            subtitle_outline: true,
            subtitle_background: "#00000080".to_string(),
            preferred_audio_languages: vec!["en".to_string(), "es".to_string()],
            preferred_subtitle_languages: vec!["en".to_string(), "es".to_string()],
            hardware_acceleration: true,
            preferred_hw_accel: "auto".to_string(),
        }
    }
}

/// Session playback state (in-memory)
#[derive(Debug, Default)]
pub struct SessionPlaybackState {
    pub current_media: Option<String>,
    pub position: u64,
    pub duration: u64,
    pub volume: f32,
    pub is_playing: bool,
    pub is_muted: bool,
    pub speed: f32,
    pub subtitle_track: Option<usize>,
    pub audio_track: Option<usize>,
    pub fullscreen: bool,
}

impl SessionPlaybackState {
    pub fn new() -> Self {
        Self::default()
    }

    pub fn reset(&mut self) {
        *self = Self::default();
    }

    pub fn progress_percent(&self) -> f32 {
        if self.duration == 0 {
            0.0
        } else {
            (self.position as f32 / self.duration as f32) * 100.0
        }
    }
}

/// Shared playback state for multi-device sync
pub struct SharedPlaybackState {
    inner: Arc<Mutex<SessionPlaybackState>>,
}

impl SharedPlaybackState {
    pub fn new() -> Self {
        Self {
            inner: Arc::new(Mutex::new(SessionPlaybackState::new())),
        }
    }

    pub async fn get(&self) -> SessionPlaybackState {
        self.inner.lock().await.clone()
    }

    pub async fn set_position(&self, position: u64, duration: u64) {
        let mut state = self.inner.lock().await;
        state.position = position;
        state.duration = duration;
    }

    pub async fn set_playing(&self, playing: bool) {
        self.inner.lock().await.is_playing = playing;
    }

    pub async fn set_volume(&self, volume: f32) {
        self.inner.lock().await.volume = volume.clamp(0.0, 1.0);
    }

    pub async fn set_speed(&self, speed: f32) {
        self.inner.lock().await.speed = speed.clamp(0.25, 4.0);
    }
}

use std::time::Duration;

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_local_playback_history() {
        let mut history = LocalPlaybackHistory::new();

        let progress = PlaybackProgress {
            user_id: "user1".to_string(),
            media_id: "media1".to_string(),
            position_ms: 50000,
            duration_ms: 100000,
            completed: false,
            updated_at: Utc::now(),
        };

        history.add(progress.clone());
        assert!(history.get("media1").is_some());

        history.remove("media1");
        assert!(history.get("media1").is_none());
    }

    #[test]
    fn test_playback_settings_default() {
        let settings = PlaybackSettings::default();
        assert_eq!(settings.default_volume, 0.8);
        assert!(settings.remember_position);
    }

    #[test]
    fn test_session_playback_state() {
        let mut state = SessionPlaybackState::new();
        state.position = 5000;
        state.duration = 10000;
        assert_eq!(state.progress_percent(), 50.0);
    }
}
