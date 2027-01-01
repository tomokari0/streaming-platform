//! Data models for the streaming platform

use chrono::{DateTime, Utc};
use serde::{Deserialize, Serialize};
use uuid::Uuid;

/// User model (synced with Firestore 'users' collection)
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct User {
    pub uid: String,
    pub display_name: String,
    pub email: String,
    pub photo_url: Option<String>,
    pub role: String, // "user", "admin", "moderator"
    #[serde(with = "chrono::serde::ts_seconds_option")]
    pub created_at: Option<DateTime<Utc>>,
    #[serde(with = "chrono::serde::ts_seconds_option")]
    pub last_login: Option<DateTime<Utc>>,
}

impl User {
    pub fn new(uid: String, email: String, display_name: String) -> Self {
        Self {
            uid,
            display_name,
            email,
            photo_url: None,
            role: "user".to_string(),
            created_at: Some(Utc::now()),
            last_login: Some(Utc::now()),
        }
    }

    pub fn is_admin(&self) -> bool {
        self.role == "admin"
    }

    pub fn initials(&self) -> String {
        self.display_name
            .split_whitespace()
            .map(|w| w.chars().next().unwrap_or('?'))
            .take(2)
            .collect::<String>()
            .to_uppercase()
    }
}

/// Category model (synced with Firestore 'categories' collection)
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Category {
    pub id: String,
    pub name: String,
    pub description: String,
    pub image_url: Option<String>,
    pub is_active: bool,
    pub is_featured: bool,
    pub order: i32,
    #[serde(with = "chrono::serde::ts_seconds_option")]
    pub created_at: Option<DateTime<Utc>>,
    #[serde(with = "chrono::serde::ts_seconds_option")]
    pub updated_at: Option<DateTime<Utc>>,
}

impl Category {
    pub fn new(id: String, name: String, description: String) -> Self {
        let now = Utc::now();
        Self {
            id,
            name,
            description,
            image_url: None,
            is_active: true,
            is_featured: false,
            order: 0,
            created_at: Some(now),
            updated_at: Some(now),
        }
    }

    pub fn display_name(&self) -> &str {
        &self.name
    }
}

/// Media type enumeration
#[derive(Debug, Clone, Copy, Serialize, Deserialize, PartialEq, Eq, Hash)]
#[serde(rename_all = "snake_case")]
pub enum MediaType {
    Movie,
    Series,
    Episode,
    Live,
}

/// Media item model (movies, series, episodes)
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct MediaItem {
    pub id: String,
    pub title: String,
    pub description: String,
    pub media_type: MediaType,
    pub category_ids: Vec<String>,
    pub poster_url: Option<String>,
    pub backdrop_url: Option<String>,
    pub thumbnail_url: Option<String>,
    pub video_url: Option<String>,
    pub trailer_url: Option<String>,
    pub duration_ms: Option<u64>,
    pub release_year: Option<i32>,
    pub rating: Option<f32>,
    pub maturity_rating: Option<String>, // e.g., "PG-13", "R", "TV-MA"
    pub genres: Vec<String>,
    pub cast: Vec<String>,
    pub directors: Vec<String>,
    pub subtitles: Vec<SubtitleTrack>,
    pub audio_tracks: Vec<AudioTrack>,
    pub is_featured: bool,
    pub is_trending: bool,
    pub view_count: u64,
    #[serde(with = "chrono::serde::ts_seconds_option")]
    pub created_at: Option<DateTime<Utc>>,
    #[serde(with = "chrono::serde::ts_seconds_option")]
    pub updated_at: Option<DateTime<Utc>>,
    // Series-specific fields
    pub season_number: Option<u32>,
    pub episode_number: Option<u32>,
    pub series_id: Option<String>,
}

impl MediaItem {
    pub fn new_movie(id: String, title: String, description: String) -> Self {
        let now = Utc::now();
        Self {
            id,
            title,
            description,
            media_type: MediaType::Movie,
            category_ids: Vec::new(),
            poster_url: None,
            backdrop_url: None,
            thumbnail_url: None,
            video_url: None,
            trailer_url: None,
            duration_ms: None,
            release_year: None,
            rating: None,
            maturity_rating: None,
            genres: Vec::new(),
            cast: Vec::new(),
            directors: Vec::new(),
            subtitles: Vec::new(),
            audio_tracks: Vec::new(),
            is_featured: false,
            is_trending: false,
            view_count: 0,
            created_at: Some(now),
            updated_at: Some(now),
            season_number: None,
            episode_number: None,
            series_id: None,
        }
    }

    pub fn new_series(id: String, title: String, description: String) -> Self {
        let mut item = Self::new_movie(id, title, description);
        item.media_type = MediaType::Series;
        item
    }

    pub fn new_episode(
        id: String,
        title: String,
        description: String,
        series_id: String,
        season: u32,
        episode: u32,
    ) -> Self {
        let mut item = Self::new_movie(id, title, description);
        item.media_type = MediaType::Episode;
        item.series_id = Some(series_id);
        item.season_number = Some(season);
        item.episode_number = Some(episode);
        item
    }

    pub fn display_title(&self) -> String {
        match self.media_type {
            MediaType::Episode => {
                if let (Some(season), Some(episode)) = (self.season_number, self.episode_number) {
                    format!("{} - S{:02}E{:02}", self.title, season, episode)
                } else {
                    self.title.clone()
                }
            }
            _ => self.title.clone(),
        }
    }

    pub fn formatted_duration(&self) -> Option<String> {
        self.duration_ms.map(|ms| {
            let total_seconds = ms / 1000;
            let hours = total_seconds / 3600;
            let minutes = (total_seconds % 3600) / 60;
            if hours > 0 {
                format!("{}h {}m", hours, minutes)
            } else {
                format!("{}m", minutes)
            }
        })
    }

    pub fn has_subtitles(&self) -> bool {
        !self.subtitles.is_empty()
    }

    pub fn has_multiple_audio_tracks(&self) -> bool {
        self.audio_tracks.len() > 1
    }

    pub fn default_subtitle(&self) -> Option<&SubtitleTrack> {
        self.subtitles
            .iter()
            .find(|s| s.is_default)
            .or_else(|| self.subtitles.first())
    }

    pub fn default_audio_track(&self) -> Option<&AudioTrack> {
        self.audio_tracks
            .iter()
            .find(|a| a.is_default)
            .or_else(|| self.audio_tracks.first())
    }
}

/// Subtitle track model
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct SubtitleTrack {
    pub id: String,
    pub language: String,
    pub language_name: String,
    pub url: String,
    pub format: SubtitleFormat,
    pub is_default: bool,
    pub is_forced: bool,
    pub is_sdh: bool, // Subtitles for the Deaf and Hard of Hearing
}

#[derive(Debug, Clone, Copy, Serialize, Deserialize, PartialEq, Eq)]
#[serde(rename_all = "lowercase")]
pub enum SubtitleFormat {
    Srt,
    WebVtt,
    Ass,
    Ssa,
}

/// Audio track model
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct AudioTrack {
    pub id: String,
    pub language: String,
    pub language_name: String,
    pub codec: String,
    pub channels: u32,
    pub bitrate: Option<u32>,
    pub is_default: bool,
    pub is_original: bool,
    pub is_audio_description: bool,
}

/// Playback progress for "continue watching"
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct PlaybackProgress {
    pub user_id: String,
    pub media_id: String,
    pub position_ms: u64,
    pub duration_ms: u64,
    pub completed: bool,
    #[serde(with = "chrono::serde::ts_seconds")]
    pub updated_at: DateTime<Utc>,
}

impl PlaybackProgress {
    pub fn progress_percent(&self) -> f32 {
        if self.duration_ms == 0 {
            0.0
        } else {
            (self.position_ms as f32 / self.duration_ms as f32) * 100.0
        }
    }

    pub fn is_near_end(&self, threshold_percent: f32) -> bool {
        self.progress_percent() >= 100.0 - threshold_percent
    }
}

/// User's list item (My List)
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct MyListItem {
    pub user_id: String,
    pub media_id: String,
    #[serde(with = "chrono::serde::ts_seconds")]
    pub added_at: DateTime<Utc>,
}

/// Search result
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct SearchResult {
    pub query: String,
    pub media: Vec<MediaItem>,
    pub categories: Vec<Category>,
    pub total_results: usize,
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_media_item_display_title() {
        let movie = MediaItem::new_movie(
            "1".to_string(),
            "Test Movie".to_string(),
            "Desc".to_string(),
        );
        assert_eq!(movie.display_title(), "Test Movie");

        let episode = MediaItem::new_episode(
            "2".to_string(),
            "Pilot".to_string(),
            "Desc".to_string(),
            "series-1".to_string(),
            1,
            3,
        );
        assert_eq!(episode.display_title(), "Pilot - S01E03");
    }

    #[test]
    fn test_formatted_duration() {
        let mut item =
            MediaItem::new_movie("1".to_string(), "Test".to_string(), "Desc".to_string());
        assert_eq!(item.formatted_duration(), None);

        item.duration_ms = Some(7200000); // 2 hours
        assert_eq!(item.formatted_duration(), Some("2h 0m".to_string()));

        item.duration_ms = Some(5400000); // 1.5 hours
        assert_eq!(item.formatted_duration(), Some("1h 30m".to_string()));

        item.duration_ms = Some(2700000); // 45 minutes
        assert_eq!(item.formatted_duration(), Some("45m".to_string()));
    }

    #[test]
    fn test_playback_progress() {
        let progress = PlaybackProgress {
            user_id: "user1".to_string(),
            media_id: "media1".to_string(),
            position_ms: 500000,
            duration_ms: 1000000,
            completed: false,
            updated_at: Utc::now(),
        };

        assert_eq!(progress.progress_percent(), 50.0);
        assert!(!progress.is_near_end(10.0));
        assert!(progress.is_near_end(60.0));
    }
}
