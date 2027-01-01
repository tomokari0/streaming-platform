//! Subtitle handling for media playback

use crate::core::errors::{AppError, StreamingError};
use crate::models::{SubtitleFormat, SubtitleTrack};
use crate::streaming::gstreamer_integration::{GstPlayer, SubtitleTrackInfo};
use std::collections::HashMap;
use tracing::{debug, warn};

/// Subtitle manager for loading and rendering subtitles
pub struct SubtitleManager {
    tracks: Vec<SubtitleTrack>,
    current_track: Option<usize>,
    subtitle_delay: i64, // milliseconds
    font_size: u32,
    color: String,
    outline: bool,
    background: String,
    // Parsed cues for the current track
    current_cues: Vec<SubtitleCue>,
}

impl SubtitleManager {
    pub fn new() -> Self {
        Self {
            tracks: Vec::new(),
            current_track: None,
            subtitle_delay: 0,
            font_size: 18,
            color: "#FFFFFF".to_string(),
            outline: true,
            background: "#00000080".to_string(),
        }
    }

    /// Set available subtitle tracks from GStreamer
    pub fn set_tracks_from_gstreamer(&mut self, tracks: Vec<SubtitleTrackInfo>) {
        self.tracks = tracks
            .into_iter()
            .map(|t| SubtitleTrack {
                id: t.index.to_string(),
                language: t.language,
                language_name: t.language_code,
                url: String::new(), // Internal tracks
                format: match t.format.as_str() {
                    "subtitle/x-srt" | "application/x-srt" => SubtitleFormat::Srt,
                    "subtitle/x-webvtt" | "application/x-webvtt" => SubtitleFormat::WebVtt,
                    _ => SubtitleFormat::Srt,
                },
                is_default: t.is_default,
                is_forced: t.is_forced,
                is_sdh: t.is_sdh,
            })
            .collect();

        // Select default track
        if self.current_track.is_none() && !self.tracks.is_empty() {
            self.current_track = self.tracks.iter().position(|t| t.is_default);
            if self.current_track.is_none() {
                self.current_track = Some(0);
            }
        }
    }

    /// Set subtitle tracks from media metadata
    pub fn set_tracks(&mut self, tracks: Vec<SubtitleTrack>) {
        self.tracks = tracks;
        if self.current_track.is_none() && !self.tracks.is_empty() {
            self.current_track = self.tracks.iter().position(|t| t.is_default);
            if self.current_track.is_none() {
                self.current_track = Some(0);
            }
        }
    }

    /// Get all subtitle tracks
    pub fn tracks(&self) -> &[SubtitleTrack] {
        &self.tracks
    }

    /// Get current subtitle track
    pub fn current(&self) -> Option<&SubtitleTrack> {
        self.current_track.and_then(|i| self.tracks.get(i))
    }

    /// Select subtitle track by index
    pub fn select(&mut self, index: Option<usize>) -> Result<(), AppError> {
        match index {
            Some(i) if i < self.tracks.len() => {
                self.current_track = Some(i);
                // Clear cues for new track
                self.current_cues.clear();
                Ok(())
            }
            Some(_) => Err(AppError::Streaming(StreamingError::Subtitle(
                "Invalid subtitle track index".to_string(),
            ))),
            None => {
                self.current_track = None;
                self.current_cues.clear();
                Ok(())
            }
        }
    }

    /// Load and parse cues for the currently selected track from its URL
    pub async fn load_current_track_cues(&mut self) -> Result<Vec<SubtitleCue>, AppError> {
        if let Some(track) = self.current() {
            if !track.url.is_empty() {
                let cues = match track.format {
                    SubtitleFormat::Srt => {
                        let content = self.fetch_url(&track.url).await?;
                        Self::parse_srt(&content)
                    }
                    SubtitleFormat::WebVtt => {
                        let content = self.fetch_url(&track.url).await?;
                        Self::parse_webvtt(&content)
                    }
                    _ => {
                        return Err(AppError::Streaming(StreamingError::Subtitle(
                            "Unsupported subtitle format".to_string(),
                        )));
                    }
                };
                self.current_cues = cues.clone();
                Ok(cues)
            } else {
                Ok(Vec::new())
            }
        } else {
            Ok(Vec::new())
        }
    }

    /// Fetch content from URL
    async fn fetch_url(&self, url: &str) -> Result<String, AppError> {
        let client = reqwest::Client::new();
        let response = client.get(url).send().await?;
        Ok(response.text().await?)
    }

    /// Load external subtitle file and parse cues
    pub async fn load_external(
        &mut self,
        url: &str,
        format: SubtitleFormat,
    ) -> Result<Vec<SubtitleCue>, AppError> {
        let client = reqwest::Client::new();
        let response = client.get(url).send().await?;
        let content = response.text().await?;

        let cues = match format {
            SubtitleFormat::Srt => Self::parse_srt(&content),
            SubtitleFormat::WebVtt => Self::parse_webvtt(&content),
            _ => {
                return Err(AppError::Streaming(StreamingError::Subtitle(
                    "Unsupported subtitle format".to_string(),
                )));
            }
        };

        // Store cues for current track
        self.current_cues = cues.clone();
        Ok(cues)
    }

    /// Parse SRT content
    pub fn parse_srt(content: &str) -> Vec<SubtitleCue> {
        let mut cues = Vec::new();
        let mut lines = content.lines().peekable();

        while lines.peek().is_some() {
            // Skip index line
            if let Some(line) = lines.next() {
                if line.trim().is_empty() {
                    continue;
                }

                // Parse time line
                if let Some(time_line) = lines.next() {
                    if let Some((start, end)) = parse_srt_time(time_line) {
                        // Collect text lines until empty line
                        let mut text = String::new();
                        for line in lines.by_ref() {
                            if line.trim().is_empty() {
                                break;
                            }
                            if !text.is_empty() {
                                text.push('\n');
                            }
                            text.push_str(line);
                        }
                        cues.push(SubtitleCue { start, end, text });
                    }
                }
            }
        }
        cues
    }

    /// Parse WebVTT content
    pub fn parse_webvtt(content: &str) -> Vec<SubtitleCue> {
        let mut cues = Vec::new();
        let mut lines = content.lines().peekable();

        // Skip WEBVTT header
        while let Some(line) = lines.next() {
            if line.trim().is_empty() {
                break;
            }
        }

        while lines.peek().is_some() {
            if let Some(line) = lines.next() {
                if line.trim().is_empty() {
                    continue;
                }
                if let Some((start, end)) = parse_webvtt_time(line) {
                    let mut text = String::new();
                    for line in lines.by_ref() {
                        if line.trim().is_empty() {
                            break;
                        }
                        if !text.is_empty() {
                            text.push('\n');
                        }
                        text.push_str(line);
                    }
                    cues.push(SubtitleCue { start, end, text });
                }
            }
        }
        cues
    }

    /// Get subtitle cues for current position
    pub fn get_cues_at_position(&self, position_ms: u64) -> Vec<SubtitleCue> {
        let adjusted_position = position_ms.saturating_add_signed(self.subtitle_delay);

        self.current_cues
            .iter()
            .filter(|cue| {
                let start = cue.start.saturating_add_signed(self.subtitle_delay);
                let end = cue.end.saturating_add_signed(self.subtitle_delay);
                adjusted_position >= start && adjusted_position < end
            })
            .cloned()
            .collect()
    }

    /// Set subtitle delay
    pub fn set_delay(&mut self, delay_ms: i64) {
        self.subtitle_delay = delay_ms;
    }

    /// Get subtitle delay
    pub fn delay(&self) -> i64 {
        self.subtitle_delay
    }

    /// Set font size
    pub fn set_font_size(&mut self, size: u32) {
        self.font_size = size.clamp(10, 48);
    }

    /// Set color
    pub fn set_color(&mut self, color: String) {
        self.color = color;
    }

    /// Set outline
    pub fn set_outline(&mut self, outline: bool) {
        self.outline = outline;
    }

    /// Set background
    pub fn set_background(&mut self, background: String) {
        self.background = background;
    }
}

impl Default for SubtitleManager {
    fn default() -> Self {
        Self::new()
    }
}

fn parse_srt_time(line: &str) -> Option<(u64, u64)> {
    // Format: 00:00:20,000 --> 00:00:24,400
    let parts: Vec<&str> = line.split("-->").collect();
    if parts.len() != 2 {
        return None;
    }
    let start = parse_srt_timestamp(parts[0].trim())?;
    let end = parse_srt_timestamp(parts[1].trim())?;
    Some((start, end))
}

fn parse_srt_timestamp(ts: &str) -> Option<u64> {
    // Format: 00:00:20,000
    let parts: Vec<&str> = ts.split(':').collect();
    if parts.len() != 3 {
        return None;
    }
    let hours: u64 = parts[0].parse().ok()?;
    let minutes: u64 = parts[1].parse().ok()?;
    let sec_ms: Vec<&str> = parts[2].split(',').collect();
    if sec_ms.len() != 2 {
        return None;
    }
    let seconds: u64 = sec_ms[0].parse().ok()?;
    let millis: u64 = sec_ms[1].parse().ok()?;
    Some(((hours * 3600 + minutes * 60 + seconds) * 1000) + millis)
}

fn parse_webvtt_time(line: &str) -> Option<(u64, u64)> {
    // Format: 00:00:20.000 --> 00:00:24.400
    let parts: Vec<&str> = line.split("-->").collect();
    if parts.len() != 2 {
        return None;
    }
    let start = parse_webvtt_timestamp(parts[0].trim())?;
    let end = parse_webvtt_timestamp(parts[1].trim())?;
    Some((start, end))
}

fn parse_webvtt_timestamp(ts: &str) -> Option<u64> {
    // Format: 00:00:20.000
    let parts: Vec<&str> = ts.split(':').collect();
    if parts.len() != 3 {
        return None;
    }
    let hours: u64 = parts[0].parse().ok()?;
    let minutes: u64 = parts[1].parse().ok()?;
    let sec_ms: Vec<&str> = parts[2].split('.').collect();
    if sec_ms.len() != 2 {
        return None;
    }
    let seconds: u64 = sec_ms[0].parse().ok()?;
    let millis: u64 = sec_ms[1].parse().ok()?;
    Some(((hours * 3600 + minutes * 60 + seconds) * 1000) + millis)
}

/// Subtitle cue with timing and text
#[derive(Debug, Clone)]
pub struct SubtitleCue {
    pub start: u64, // milliseconds
    pub end: u64,   // milliseconds
    pub text: String,
}

/// External subtitle loader
pub struct ExternalSubtitleLoader {
    cache: HashMap<String, Vec<SubtitleCue>>,
}

impl ExternalSubtitleLoader {
    pub fn new() -> Self {
        Self {
            cache: HashMap::new(),
        }
    }

    pub async fn load(
        &mut self,
        url: &str,
        format: SubtitleFormat,
    ) -> Result<Vec<SubtitleCue>, AppError> {
        if let Some(cached) = self.cache.get(url) {
            return Ok(cached.clone());
        }

        let client = reqwest::Client::new();
        let response = client.get(url).send().await?;
        let content = response.text().await?;

        let cues = match format {
            SubtitleFormat::Srt => SubtitleManager::parse_srt(&content),
            SubtitleFormat::WebVtt => SubtitleManager::parse_webvtt(&content),
            _ => {
                return Err(AppError::Streaming(StreamingError::Subtitle(
                    "Unsupported subtitle format".to_string(),
                )))
            }
        };

        self.cache.insert(url.to_string(), cues.clone());
        Ok(cues)
    }
}

impl Default for ExternalSubtitleLoader {
    fn default() -> Self {
        Self::new()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_parse_srt_timestamp() {
        assert_eq!(parse_srt_timestamp("00:00:20,000"), Some(20000));
        assert_eq!(parse_srt_timestamp("01:30:45,500"), Some(5445500));
    }

    #[test]
    fn test_parse_webvtt_timestamp() {
        assert_eq!(parse_webvtt_timestamp("00:00:20.000"), Some(20000));
        assert_eq!(parse_webvtt_timestamp("01:30:45.500"), Some(5445500));
    }

    #[test]
    fn test_parse_srt() {
        let srt = r#"1
00:00:20,000 --> 00:00:24,400
Hello world

2
00:00:25,000 --> 00:00:29,000
Second subtitle"#;

        let cues = SubtitleManager::parse_srt(srt);
        assert_eq!(cues.len(), 2);
        assert_eq!(cues[0].start, 20000);
        assert_eq!(cues[0].end, 24400);
        assert_eq!(cues[0].text, "Hello world");
    }

    #[test]
    fn test_parse_webvtt() {
        let vtt = r#"WEBVTT

1
00:00:20.000 --> 00:00:24.400
Hello world

2
00:00:25.000 --> 00:00:29.000
Second subtitle"#;

        let cues = SubtitleManager::parse_webvtt(vtt);
        assert_eq!(cues.len(), 2);
        assert_eq!(cues[0].start, 20000);
        assert_eq!(cues[0].end, 24400);
    }
}
