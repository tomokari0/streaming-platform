//! GStreamer integration bridge for Slint UI

use crate::core::errors::{AppError, StreamingError};
use gstreamer as gst;
use gstreamer_player as gst_player;
use gstreamer_video as gst_video;
use std::os::raw::c_void;

/// Video sink wrapper for Slint integration
pub struct VideoSink {
    element: gst::Element,
    window_handle: Option<gst_video::VideoOverlayHandle>,
}

impl VideoSink {
    /// Create a new video sink for the platform
    pub fn new() -> Result<Self, AppError> {
        // Use platform-appropriate video sink
        #[cfg(target_os = "windows")]
        let sink = gst::ElementFactory::make("d3d11videosink")
            .name("video-sink")
            .build()
            .map_err(|_| {
                AppError::Streaming(StreamingError::VideoSink(
                    "Failed to create d3d11videosink".to_string(),
                ))
            })?;

        #[cfg(target_os = "linux")]
        let sink = gst::ElementFactory::make("glimagesink")
            .name("video-sink")
            .build()
            .map_err(|_| {
                AppError::Streaming(StreamingError::VideoSink(
                    "Failed to create glimagesink".to_string(),
                ))
            })?;

        Ok(Self {
            element: sink,
            window_handle: None,
        })
    }

    /// Set the window handle for video rendering
    pub fn set_window_handle(
        &mut self,
        handle: gst_video::VideoOverlayHandle,
    ) -> Result<(), AppError> {
        self.window_handle = Some(handle);

        if let Ok(overlay) = self.element.dynamic_cast::<gst_video::VideoOverlay>() {
            overlay.set_window_handle(handle);
            Ok(())
        } else {
            Err(AppError::Streaming(StreamingError::VideoSink(
                "Element does not implement VideoOverlay".to_string(),
            )))
        }
    }

    /// Get the underlying GStreamer element
    pub fn element(&self) -> &gst::Element {
        &self.element
    }

    /// Force redraw (for Slint integration)
    pub fn force_redraw(&self) {
        if let Ok(overlay) = self.element.dynamic_cast::<gst_video::VideoOverlay>() {
            overlay.expose();
        }
    }
}

impl Default for VideoSink {
    fn default() -> Self {
        Self::new().expect("Failed to create default VideoSink")
    }
}

/// GStreamer pipeline wrapper for high-level playback control
pub struct GstPipeline {
    pipeline: gst::Pipeline,
    player: Option<gst_player::Player>,
    video_sink: Option<VideoSink>,
}

impl GstPipeline {
    pub fn new() -> Result<Self, AppError> {
        let pipeline = gst::Pipeline::new();
        Ok(Self {
            pipeline,
            player: None,
            video_sink: None,
        })
    }

    /// Initialize with gstreamer-player
    pub fn init_player(&mut self) -> Result<(), AppError> {
        let player = gst_player::Player::new()
            .map_err(|e| AppError::Streaming(StreamingError::GStreamerInit(e.to_string())))?;

        self.player = Some(player);
        Ok(())
    }

    /// Set media URI
    pub fn set_uri(&self, uri: &str) -> Result<(), AppError> {
        if let Some(player) = &self.player {
            player
                .set_uri(uri)
                .map_err(|e| AppError::Streaming(StreamingError::SourceNotFound(e.to_string())))?;
        }
        Ok(())
    }

    /// Play
    pub fn play(&self) -> Result<(), AppError> {
        if let Some(player) = &self.player {
            player
                .play()
                .map_err(|e| AppError::Streaming(StreamingError::PlaybackFailed(e.to_string())))?;
        }
        Ok(())
    }

    /// Pause
    pub fn pause(&self) -> Result<(), AppError> {
        if let Some(player) = &self.player {
            player
                .pause()
                .map_err(|e| AppError::Streaming(StreamingError::PlaybackFailed(e.to_string())))?;
        }
        Ok(())
    }

    /// Stop
    pub fn stop(&self) -> Result<(), AppError> {
        if let Some(player) = &self.player {
            player
                .stop()
                .map_err(|e| AppError::Streaming(StreamingError::PlaybackFailed(e.to_string())))?;
        }
        Ok(())
    }

    /// Seek to position (milliseconds)
    pub fn seek(&self, position_ms: u64) -> Result<(), AppError> {
        if let Some(player) = &self.player {
            let position = gst::ClockTime::from_mseconds(position_ms);
            player
                .seek(position, gst::SeekFlags::FLUSH | gst::SeekFlags::KEY_UNIT)
                .map_err(|e| AppError::Streaming(StreamingError::SeekFailed(e.to_string())))?;
        }
        Ok(())
    }

    /// Set volume (0.0 - 1.0)
    pub fn set_volume(&self, volume: f32) -> Result<(), AppError> {
        if let Some(player) = &self.player {
            player
                .set_volume(volume as f64)
                .map_err(|e| AppError::Streaming(StreamingError::PlaybackFailed(e.to_string())))?;
        }
        Ok(())
    }

    /// Set mute
    pub fn set_mute(&self, mute: bool) -> Result<(), AppError> {
        if let Some(player) = &self.player {
            player
                .set_mute(mute)
                .map_err(|e| AppError::Streaming(StreamingError::PlaybackFailed(e.to_string())))?;
        }
        Ok(())
    }

    /// Set playback rate
    pub fn set_rate(&self, rate: f32) -> Result<(), AppError> {
        if let Some(player) = &self.player {
            player
                .set_playback_rate(rate as f64)
                .map_err(|e| AppError::Streaming(StreamingError::PlaybackFailed(e.to_string())))?;
        }
        Ok(())
    }

    /// Select subtitle stream
    pub fn select_subtitle(&self, index: Option<usize>) -> Result<(), AppError> {
        if let Some(player) = &self.player {
            match index {
                Some(i) => player.select_subtitle_stream(i as u32),
                None => player.select_subtitle_stream(u32::MAX),
            }
            .map_err(|e| AppError::Streaming(StreamingError::Subtitle(e.to_string())))?;
        }
        Ok(())
    }

    /// Select audio stream
    pub fn select_audio(&self, index: Option<usize>) -> Result<(), AppError> {
        if let Some(player) = &self.player {
            match index {
                Some(i) => player.select_audio_stream(i as u32),
                None => return Ok(()),
            }
            .map_err(|e| AppError::Streaming(StreamingError::AudioTrack(e.to_string())))?;
        }
        Ok(())
    }

    /// Get current position in milliseconds
    pub fn position(&self) -> u64 {
        self.player
            .as_ref()
            .and_then(|p| p.current_position())
            .map(|t| t.mseconds())
            .unwrap_or(0)
    }

    /// Get duration in milliseconds
    pub fn duration(&self) -> u64 {
        self.player
            .as_ref()
            .and_then(|p| p.duration())
            .map(|t| t.mseconds())
            .unwrap_or(0)
    }

    /// Get available subtitle streams
    pub fn subtitle_streams(&self) -> Vec<SubtitleStreamInfo> {
        self.player
            .as_ref()
            .map(|p| p.subtitle_streams())
            .unwrap_or_default()
            .into_iter()
            .map(|s| SubtitleStreamInfo {
                index: s.index(),
                language: s.language().unwrap_or_default().to_string(),
                language_code: s.language_code().unwrap_or_default().to_string(),
            })
            .collect()
    }

    /// Get available audio streams
    pub fn audio_streams(&self) -> Vec<AudioStreamInfo> {
        self.player
            .as_ref()
            .map(|p| p.audio_streams())
            .unwrap_or_default()
            .into_iter()
            .map(|s| AudioStreamInfo {
                index: s.index(),
                language: s.language().unwrap_or_default().to_string(),
                language_code: s.language_code().unwrap_or_default().to_string(),
            })
            .collect()
    }

    /// Connect to GStreamer bus for messages
    pub fn connect_bus<F>(&self, callback: F)
    where
        F: Fn(gst::Message) + Send + 'static,
    {
        if let Some(player) = &self.player {
            let bus = player.bus().clone();
            bus.add_watch(move |_, msg| {
                callback(msg);
                glib::ControlFlow::Continue
            });
        }
    }
}

impl Default for GstPipeline {
    fn default() -> Self {
        Self::new().expect("Failed to create default GstPipeline")
    }
}

/// Subtitle stream info
#[derive(Debug, Clone)]
pub struct SubtitleStreamInfo {
    pub index: u32,
    pub language: String,
    pub language_code: String,
}

/// Audio stream info
#[derive(Debug, Clone)]
pub struct AudioStreamInfo {
    pub index: u32,
    pub language: String,
    pub language_code: String,
}

/// Hardware acceleration detection
pub fn detect_hardware_acceleration() -> HwAccelInfo {
    let mut info = HwAccelInfo::default();

    // Check for VA-API (Intel/AMD on Linux)
    #[cfg(target_os = "linux")]
    {
        if std::path::Path::new("/dev/dri/renderD128").exists() {
            info.vaapi = true;
        }
    }

    // Check for NVDEC (NVIDIA)
    #[cfg(target_os = "linux")]
    {
        if std::path::Path::new("/dev/nvidia0").exists() {
            info.nvdec = true;
        }
    }

    // Windows D3D11VA
    #[cfg(target_os = "windows")]
    {
        info.d3d11va = true;
    }

    info
}

/// Hardware acceleration capabilities
#[derive(Debug, Default, Clone)]
pub struct HwAccelInfo {
    pub vaapi: bool,
    pub nvdec: bool,
    pub d3d11va: bool,
    pub videotoolbox: bool,
}

impl HwAccelInfo {
    pub fn best_available(&self) -> Option<&'static str> {
        if self.nvdec {
            return Some("nvdec");
        }
        if self.vaapi {
            return Some("vaapi");
        }
        if self.d3d11va {
            return Some("d3d11va");
        }
        if self.videotoolbox {
            return Some("videotoolbox");
        }
        None
    }
}

/// Initialize GStreamer with custom plugin path
pub fn init_gstreamer(plugin_path: Option<&str>) -> Result<(), AppError> {
    if let Some(path) = plugin_path {
        std::env::set_var("GST_PLUGIN_PATH", path);
    }

    gst::init().map_err(|e| AppError::Streaming(StreamingError::GStreamerInit(e.to_string())))?;

    // Register custom plugins if needed
    // gst::Registry::get().add_plugin(...)

    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_hw_accel_detection() {
        let info = detect_hardware_acceleration();
        // Just test it runs without panic
        let _ = info.best_available();
    }
}
