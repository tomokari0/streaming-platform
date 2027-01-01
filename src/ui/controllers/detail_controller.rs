//! Detail Controller - Handles content detail screen logic

use crate::core::{AppResult, AppState};
use crate::database::DatabaseService;
use crate::models::{MediaItem, MediaType};
use crate::streaming::StreamingService;
use crate::ui::toast_controller::ToastController;
use std::sync::Arc;
use tracing::{debug, info, warn};

pub struct DetailController {
    state: &'static AppState,
    database_service: Arc<DatabaseService>,
    streaming_service: Arc<StreamingService>,
    toast: Arc<ToastController>,
    current_media_id: parking_lot::Mutex<Option<String>>,
}

impl DetailController {
    pub fn new(
        state: &'static AppState,
        database_service: Arc<DatabaseService>,
        streaming_service: Arc<StreamingService>,
    ) -> Self {
        Self {
            state,
            database_service,
            streaming_service,
            toast: Arc::new(ToastController::new(state)),
            current_media_id: parking_lot::Mutex::new(None),
        }
    }

    pub async fn setup_callbacks(&self) -> AppResult<()> {
        info!("Setting up detail controller callbacks");
        Ok(())
    }

    /// Load media details
    pub async fn load_media(&self, media_id: String) -> AppResult<()> {
        debug!("Loading media details for: {}", media_id);

        *self.current_media_id.lock() = Some(media_id.clone());
        self.state.set_loading(true);

        // In a real implementation, this would fetch from Firestore
        // For now, load mock data
        self.load_mock_media(media_id).await;

        self.state.set_loading(false);
        Ok(())
    }

    /// Load mock media data
    async fn load_mock_media(&self, media_id: String) {
        let mut media = MediaItem::new_movie(
            media_id.clone(),
            "Título de la Película".to_string(),
            "Esta es una descripción detallada de la película o serie. Aquí se mostraría la sinopsis completa con información sobre la trama, personajes y más detalles interesantes.".to_string()
        );

        media.poster_url = Some("https://via.placeholder.com/300x450".to_string());
        media.backdrop_url = Some("https://via.placeholder.com/1920x1080".to_string());
        media.rating = Some(8.7);
        media.maturity_rating = Some("PG-13".to_string());
        media.duration_ms = Some(8520000); // 2h 22m
        media.release_year = Some(2023);
        media.genres = vec![
            "Drama".to_string(),
            "Ciencia Ficción".to_string(),
            "Acción".to_string(),
        ];
        media.cast = vec![
            "Actor Principal".to_string(),
            "Actor Secundario".to_string(),
            "Actriz Principal".to_string(),
        ];
        media.directors = vec!["Director Famoso".to_string()];
        media.is_featured = true;

        // Add subtitle tracks
        media.subtitles = vec![
            crate::models::SubtitleTrack {
                id: "sub-es".to_string(),
                language: "es".to_string(),
                language_name: "Español".to_string(),
                url: "https://example.com/subs/es.srt".to_string(),
                format: crate::models::SubtitleFormat::Srt,
                is_default: true,
                is_forced: false,
                is_sdh: false,
            },
            crate::models::SubtitleTrack {
                id: "sub-en".to_string(),
                language: "en".to_string(),
                language_name: "English".to_string(),
                url: "https://example.com/subs/en.srt".to_string(),
                format: crate::models::SubtitleFormat::WebVtt,
                is_default: false,
                is_forced: false,
                is_sdh: true,
            },
        ];

        // Add audio tracks
        media.audio_tracks = vec![
            crate::models::AudioTrack {
                id: "audio-es".to_string(),
                language: "es".to_string(),
                language_name: "Español".to_string(),
                codec: "AAC".to_string(),
                channels: 2,
                bitrate: Some(128000),
                is_default: true,
                is_original: false,
                is_audio_description: false,
            },
            crate::models::AudioTrack {
                id: "audio-en".to_string(),
                language: "en".to_string(),
                language_name: "English (Original)".to_string(),
                codec: "AAC".to_string(),
                channels: 6,
                bitrate: Some(256000),
                is_default: false,
                is_original: true,
                is_audio_description: false,
            },
        ];

        // The UI would display this data
        info!("Mock media loaded for detail screen: {}", media.title);
    }

    /// Get current media ID
    pub fn get_current_media_id(&self) -> Option<String> {
        self.current_media_id.lock().clone()
    }

    /// Handle play action
    pub async fn play(&self) -> AppResult<()> {
        if let Some(media_id) = self.get_current_media_id() {
            info!("Play requested for: {}", media_id);

            // Get media details (would come from state in real impl)
            let media = self.get_mock_media(&media_id).await;

            // Start playback
            if let Err(e) = self.streaming_service.play_media(&media).await {
                error!("Failed to start playback: {}", e);
                self.toast
                    .show("Error al iniciar la reproducción", "error")
                    .await;
            } else {
                // Navigate to player screen
                self.state
                    .set_screen(crate::core::Screen::Player { media_id: media.id });
            }
        }

        Ok(())
    }

    /// Handle toggle my list
    pub async fn toggle_my_list(&self) -> AppResult<()> {
        if let Some(media_id) = self.get_current_media_id() {
            let in_list = self.state.is_in_my_list(&media_id);

            if in_list {
                self.state.remove_from_my_list(&media_id);
                self.toast.show("Eliminado de mi lista", "info").await;
            } else {
                // Would need media item to add
                self.toast.show("Añadido a mi lista", "success").await;
            }
        }

        Ok(())
    }

    /// Get mock media for playback
    async fn get_mock_media(&self, media_id: &str) -> MediaItem {
        let mut media = MediaItem::new_movie(
            media_id.to_string(),
            "Título de la Película".to_string(),
            "Descripción".to_string(),
        );

        media.video_url = Some("https://example.com/video.mp4".to_string());
        media.subtitles = vec![crate::models::SubtitleTrack {
            id: "sub-es".to_string(),
            language: "es".to_string(),
            language_name: "Español".to_string(),
            url: "https://example.com/subs/es.srt".to_string(),
            format: crate::models::SubtitleFormat::Srt,
            is_default: true,
            is_forced: false,
            is_sdh: false,
        }];
        media.audio_tracks = vec![crate::models::AudioTrack {
            id: "audio-es".to_string(),
            language: "es".to_string(),
            language_name: "Español".to_string(),
            codec: "AAC".to_string(),
            channels: 2,
            bitrate: Some(128000),
            is_default: true,
            is_original: false,
            is_audio_description: false,
        }];

        media
    }

    /// Check if media is in my list
    pub fn is_in_my_list(&self) -> bool {
        if let Some(media_id) = self.get_current_media_id() {
            self.state.is_in_my_list(&media_id)
        } else {
            false
        }
    }
}
