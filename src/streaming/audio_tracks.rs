//! Audio track handling for media playback

use crate::core::errors::{AppError, StreamingError};
use crate::models::AudioTrack;
use crate::streaming::gstreamer_integration::{AudioTrackInfo, GstPlayer};
use tracing::{debug, warn};

/// Audio track manager for selecting audio streams
pub struct AudioTrackManager {
    tracks: Vec<AudioTrack>,
    current_track: Option<usize>,
    volume: f32,
    muted: bool,
}

impl AudioTrackManager {
    pub fn new() -> Self {
        Self {
            tracks: Vec::new(),
            current_track: None,
            volume: 1.0,
            muted: false,
        }
    }

    /// Set available audio tracks from GStreamer
    pub fn set_tracks_from_gstreamer(
        &mut self,
        tracks: Vec<crate::streaming::gstreamer_integration::AudioTrackInfo>,
    ) {
        self.tracks = tracks
            .into_iter()
            .map(|t| AudioTrack {
                id: t.index.to_string(),
                language: t.language,
                language_name: t.language_code,
                codec: t.codec,
                channels: t.channels,
                bitrate: t.bitrate,
                is_default: t.is_default,
                is_original: t.is_original,
                is_audio_description: t.is_audio_description,
            })
            .collect();

        // Select default/original track
        if self.current_track.is_none() && !self.tracks.is_empty() {
            self.current_track = self
                .tracks
                .iter()
                .position(|t| t.is_default || t.is_original);
            if self.current_track.is_none() {
                self.current_track = Some(0);
            }
        }
    }

    /// Set available audio tracks from media metadata
    pub fn set_tracks(&mut self, tracks: Vec<AudioTrack>) {
        self.tracks = tracks;
        if self.current_track.is_none() && !self.tracks.is_empty() {
            self.current_track = self
                .tracks
                .iter()
                .position(|t| t.is_default || t.is_original);
            if self.current_track.is_none() {
                self.current_track = Some(0);
            }
        }
    }

    /// Get all audio tracks
    pub fn tracks(&self) -> &[AudioTrack] {
        &self.tracks
    }

    /// Get current audio track
    pub fn current(&self) -> Option<&AudioTrack> {
        self.current_track.and_then(|i| self.tracks.get(i))
    }

    /// Select audio track by index
    pub fn select(&mut self, index: Option<usize>) -> Result<(), AppError> {
        match index {
            Some(i) if i < self.tracks.len() => {
                self.current_track = Some(i);
                Ok(())
            }
            Some(_) => Err(AppError::Streaming(StreamingError::AudioTrack(
                "Invalid audio track index".to_string(),
            ))),
            None => {
                self.current_track = None;
                Ok(())
            }
        }
    }

    /// Get track by language code
    pub fn get_by_language(&self, lang: &str) -> Option<&AudioTrack> {
        self.tracks.iter().find(|t| t.language == lang)
    }

    /// Get default/original track
    pub fn get_default(&self) -> Option<&AudioTrack> {
        self.tracks
            .iter()
            .find(|t| t.is_default || t.is_original)
            .or_else(|| self.tracks.first())
    }

    /// Set volume (0.0 - 1.0)
    pub fn set_volume(&mut self, volume: f32) {
        self.volume = volume.clamp(0.0, 1.0);
    }

    /// Get volume
    pub fn volume(&self) -> f32 {
        self.volume
    }

    /// Set mute
    pub fn set_muted(&mut self, muted: bool) {
        self.muted = muted;
    }

    /// Check if muted
    pub fn is_muted(&self) -> bool {
        self.muted
    }

    /// Toggle mute
    pub fn toggle_mute(&mut self) -> bool {
        self.muted = !self.muted;
        self.muted
    }
}

impl Default for AudioTrackManager {
    fn default() -> Self {
        Self::new()
    }
}

/// Audio normalization and effects
pub struct AudioProcessor {
    normalization_enabled: bool,
    target_loudness: f32, // LUFS
    dynamic_range_compression: bool,
    compressor_threshold: f32,
    compressor_ratio: f32,
}

impl AudioProcessor {
    pub fn new() -> Self {
        Self {
            normalization_enabled: false,
            target_loudness: -23.0, // EBU R128 standard
            dynamic_range_compression: false,
            compressor_threshold: -20.0,
            compressor_ratio: 4.0,
        }
    }

    pub fn set_normalization(&mut self, enabled: bool) {
        self.normalization_enabled = enabled;
    }

    pub fn set_target_loudness(&mut self, lufs: f32) {
        self.target_loudness = lufs.clamp(-31.0, -16.0);
    }

    pub fn set_dynamic_range_compression(&mut self, enabled: bool) {
        self.dynamic_range_compression = enabled;
    }

    pub fn set_compressor_threshold(&mut self, threshold_db: f32) {
        self.compressor_threshold = threshold_db.clamp(-60.0, 0.0);
    }

    pub fn set_compressor_ratio(&mut self, ratio: f32) {
        self.compressor_ratio = ratio.clamp(1.0, 20.0);
    }
}

impl Default for AudioProcessor {
    fn default() -> Self {
        Self::new()
    }
}

/// Audio channel layout detection
pub fn detect_channel_layout(channels: u32) -> &'static str {
    match channels {
        1 => "Mono",
        2 => "Stereo",
        6 => "5.1 Surround",
        8 => "7.1 Surround",
        _ => "Unknown",
    }
}

/// Audio codec info
pub struct AudioCodecInfo {
    pub name: String,
    pub description: String,
    pub supports_multichannel: bool,
    pub typical_bitrate: u32, // kbps
}

pub fn get_audio_codec_info(codec: &str) -> Option<AudioCodecInfo> {
    match codec.to_lowercase().as_str() {
        "aac" | "mp4a" => Some(AudioCodecInfo {
            name: "AAC".to_string(),
            description: "Advanced Audio Coding".to_string(),
            supports_multichannel: true,
            typical_bitrate: 128,
        }),
        "mp3" | "mpeg" => Some(AudioCodecInfo {
            name: "MP3".to_string(),
            description: "MPEG Audio Layer III".to_string(),
            supports_multichannel: false,
            typical_bitrate: 192,
        }),
        "opus" => Some(AudioCodecInfo {
            name: "Opus".to_string(),
            description: "Opus Interactive Audio Codec".to_string(),
            supports_multichannel: true,
            typical_bitrate: 128,
        }),
        "vorbis" | "ogg" => Some(AudioCodecInfo {
            name: "Vorbis".to_string(),
            description: "Ogg Vorbis".to_string(),
            supports_multichannel: true,
            typical_bitrate: 128,
        }),
        "flac" => Some(AudioCodecInfo {
            name: "FLAC".to_string(),
            description: "Free Lossless Audio Codec".to_string(),
            supports_multichannel: true,
            typical_bitrate: 800,
        }),
        "ac3" | "eac3" => Some(AudioCodecInfo {
            name: "Dolby Digital".to_string(),
            description: "Dolby Digital (AC-3)".to_string(),
            supports_multichannel: true,
            typical_bitrate: 384,
        }),
        "dts" => Some(AudioCodecInfo {
            name: "DTS".to_string(),
            description: "Digital Theater Systems".to_string(),
            supports_multichannel: true,
            typical_bitrate: 768,
        }),
        _ => None,
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_audio_track_selection() {
        let mut manager = AudioTrackManager::new();
        manager.set_tracks(vec![
            AudioTrack {
                id: "1".to_string(),
                language: "en".to_string(),
                language_name: "English".to_string(),
                codec: "aac".to_string(),
                channels: 2,
                bitrate: Some(128000),
                is_default: false,
                is_original: true,
                is_audio_description: false,
            },
            AudioTrack {
                id: "2".to_string(),
                language: "es".to_string(),
                language_name: "Spanish".to_string(),
                codec: "aac".to_string(),
                channels: 2,
                bitrate: Some(128000),
                is_default: true,
                is_original: false,
                is_audio_description: false,
            },
        ]);

        assert_eq!(manager.tracks().len(), 2);
        assert_eq!(manager.current().unwrap().language, "en"); // Original preferred
        manager.select(Some(1)).unwrap();
        assert_eq!(manager.current().unwrap().language, "es");
    }

    #[test]
    fn test_channel_layout() {
        assert_eq!(detect_channel_layout(1), "Mono");
        assert_eq!(detect_channel_layout(2), "Stereo");
        assert_eq!(detect_channel_layout(6), "5.1 Surround");
        assert_eq!(detect_channel_layout(8), "7.1 Surround");
        assert_eq!(detect_channel_layout(4), "Unknown");
    }

    #[test]
    fn test_audio_codec_info() {
        let info = get_audio_codec_info("aac").unwrap();
        assert_eq!(info.name, "AAC");
        assert!(info.supports_multichannel);

        let info = get_audio_codec_info("mp3").unwrap();
        assert!(!info.supports_multichannel);

        assert!(get_audio_codec_info("unknown").is_none());
    }
}
