//! Real GStreamer integration for media playback

use crate::core::errors::{AppError, StreamingError};
use gstreamer as gst;
use gstreamer::prelude::*;
use gstreamer_player as gst_player;
use gstreamer_player::prelude::*;
use gstreamer_video as gst_video;
use gstreamer_video::prelude::*;
use std::os::raw::c_void;
use std::sync::{Arc, Mutex};
use std::time::Duration;
use tokio::sync::mpsc;
use tracing::{debug, error, info, warn};

/// Events from the GStreamer player
#[derive(Debug, Clone)]
pub enum PlayerEvent {
    PositionUpdated {
        position: u64,
        duration: u64,
    },
    DurationChanged {
        duration: u64,
    },
    StateChanged {
        playing: bool,
    },
    Error {
        message: String,
    },
    EndOfStream,
    Buffering {
        percent: u32,
    },
    StreamsAvailable {
        subtitle_tracks: Vec<SubtitleTrackInfo>,
        audio_tracks: Vec<AudioTrackInfo>,
    },
    VideoSinkReady {
        sink: gst::Element,
    },
}

/// Subtitle track information from GStreamer
#[derive(Debug, Clone)]
pub struct SubtitleTrackInfo {
    pub index: u32,
    pub language: String,
    pub language_code: String,
    pub is_default: bool,
    pub is_forced: bool,
    pub is_sdh: bool,
    pub format: String,
}

/// Audio track information from GStreamer
#[derive(Debug, Clone)]
pub struct AudioTrackInfo {
    pub index: u32,
    pub language: String,
    pub language_code: String,
    pub codec: String,
    pub channels: u32,
    pub bitrate: Option<u32>,
    pub is_default: bool,
    pub is_original: bool,
    pub is_audio_description: bool,
}

/// High-level GStreamer player with full integration
pub struct GstPlayer {
    player: gst_player::Player,
    video_sink: Option<gst::Element>,
    event_sender: Option<mpsc::UnboundedSender<PlayerEvent>>,
    bus_watch_id: Option<glib::SourceId>,
    current_state: Arc<Mutex<gst::State>>,
    duration: Arc<Mutex<Option<gst::ClockTime>>>,
    available_subtitles: Arc<Mutex<Vec<SubtitleTrackInfo>>>,
    available_audio: Arc<Mutex<Vec<AudioTrackInfo>>>,
}

impl GstPlayer {
    /// Create a new GStreamer player
    pub fn new(
        uri: &str,
        event_sender: Option<mpsc::UnboundedSender<PlayerEvent>>,
    ) -> Result<Self, AppError> {
        // Create the gstreamer-player
        let player = gst_player::Player::new().map_err(|e| {
            AppError::Streaming(crate::core::errors::StreamingError::GStreamerInit(
                e.to_string(),
            ))
        })?;

        // Configure player
        player.set_uri(uri).map_err(|e| {
            AppError::Streaming(crate::core::errors::StreamingError::SourceNotFound(
                e.to_string(),
            ))
        })?;

        // Get video sink for window handle integration
        let video_sink = player.video_renderer();

        let mut gst_player = Self {
            player,
            video_sink,
            event_sender,
            bus_watch_id: None,
            current_state: Arc::new(Mutex::new(gst::State::Null)),
            duration: Arc::new(Mutex::new(None)),
            available_subtitles: Arc::new(Mutex::new(Vec::new())),
            available_audio: Arc::new(Mutex::new(Vec::new())),
        };

        // Connect to bus for messages
        gst_player.connect_bus();

        // Try to discover streams
        gst_player.discover_streams();

        Ok(gst_player)
    }

    /// Connect to GStreamer bus for messages
    fn connect_bus(&mut self) {
        let bus = self.player.bus().clone();
        let event_sender = self.event_sender.clone();
        let current_state = self.current_state.clone();
        let duration = self.duration.clone();
        let available_subtitles = self.available_subtitles.clone();
        let available_audio = self.available_audio.clone();

        let watch_id = bus.add_watch(move |_, msg| {
            use gst::MessageView;

            match msg.view() {
                MessageView::StateChanged(state_changed) => {
                    if state_changed.src().map(|s| s == msg.src()).unwrap_or(false) {
                        let new_state = state_changed.current();
                        *current_state.lock().unwrap() = new_state;

                        if let Some(sender) = &event_sender {
                            let playing = new_state == gst::State::Playing;
                            let _ = sender.send(PlayerEvent::StateChanged { playing });
                        }
                    }
                }
                MessageView::Eos(_) => {
                    if let Some(sender) = &event_sender {
                        let _ = sender.send(PlayerEvent::EndOfStream);
                    }
                }
                MessageView::Error(err) => {
                    let error_msg = format!("{}", err.error());
                    if let Some(sender) = &event_sender {
                        let _ = sender.send(PlayerEvent::Error { message: error_msg });
                    }
                }
                MessageView::Buffering(buffering) => {
                    let percent = buffering.percent();
                    if let Some(sender) = &event_sender {
                        let _ = sender.send(PlayerEvent::Buffering { percent });
                    }
                }
                MessageView::DurationChanged(_) => {
                    // Duration changed, will be queried on next position update
                    if let Some(sender) = &event_sender {
                        if let Some(dur) = duration.lock().unwrap() {
                            let _ = sender.send(PlayerEvent::DurationChanged {
                                duration: dur.mseconds(),
                            });
                        }
                    }
                }
                MessageView::StreamCollection(collection) => {
                    // New streams available
                    let streams = collection.streams();
                    let mut subtitles = Vec::new();
                    let mut audio = Vec::new();

                    for stream in streams {
                        let caps = stream.caps();
                        if let Some(caps) = caps {
                            let structure = caps.structure(0).unwrap();
                            let name = structure.name();

                            if name.starts_with("subtitle/") || name.starts_with("text/") {
                                subtitles.push(SubtitleTrackInfo {
                                    index: stream.index(),
                                    language: stream
                                        .stream_flags()
                                        .contains(gst::StreamFlags::SELECT)
                                        .then(|| "default".to_string())
                                        .unwrap_or_default(),
                                    language_code: stream
                                        .language()
                                        .unwrap_or_default()
                                        .to_string(),
                                    is_default: stream
                                        .stream_flags()
                                        .contains(gst::StreamFlags::SELECT),
                                    is_forced: stream
                                        .stream_flags()
                                        .contains(gst::StreamFlags::FORCED),
                                    is_sdh: stream
                                        .stream_flags()
                                        .contains(gst::StreamFlags::HEARING_IMPAIRED),
                                    format: name.to_string(),
                                });
                            } else if name.starts_with("audio/") {
                                audio.push(AudioTrackInfo {
                                    index: stream.index(),
                                    language: stream.language().unwrap_or_default().to_string(),
                                    language_code: stream
                                        .language()
                                        .unwrap_or_default()
                                        .to_string(),
                                    codec: "unknown".to_string(),
                                    channels: 2,
                                    bitrate: None,
                                    is_default: stream
                                        .stream_flags()
                                        .contains(gst::StreamFlags::SELECT),
                                    is_original: false,
                                    is_audio_description: stream
                                        .stream_flags()
                                        .contains(gst::StreamFlags::VISUAL_IMPAIRED),
                                });
                            }
                        }
                    }

                    *available_subtitles.lock().unwrap() = subtitles.clone();
                    *available_audio.lock().unwrap() = audio.clone();

                    if let Some(sender) = &event_sender {
                        let _ = sender.send(PlayerEvent::StreamsAvailable {
                            subtitle_tracks: subtitles,
                            audio_tracks: audio,
                        });
                    }
                }
                MessageView::StreamStart(_) => {
                    // Stream started
                }
                _ => {}
            }

            glib::ControlFlow::Continue
        });

        self.bus_watch_id = Some(watch_id);
    }

    /// Discover available streams
    fn discover_streams(&self) {
        // The streams will be discovered via the bus messages
        // We can also use gst_discoverer for more detailed info
    }

    /// Play
    pub fn play(&mut self) -> Result<(), AppError> {
        self.player.play().map_err(|e| {
            AppError::Streaming(crate::core::errors::StreamingError::PlaybackFailed(
                e.to_string(),
            ))
        })?;
        Ok(())
    }

    /// Pause
    pub fn pause(&mut self) -> Result<(), AppError> {
        self.player.pause().map_err(|e| {
            AppError::Streaming(crate::core::errors::StreamingError::PlaybackFailed(
                e.to_string(),
            ))
        })?;
        Ok(())
    }

    /// Stop
    pub fn stop(&mut self) -> Result<(), AppError> {
        self.player.stop().map_err(|e| {
            AppError::Streaming(crate::core::errors::StreamingError::PlaybackFailed(
                e.to_string(),
            ))
        })?;
        Ok(())
    }

    /// Seek to position
    pub fn seek(&mut self, position_ms: u64) -> Result<(), AppError> {
        let position = gst::ClockTime::from_mseconds(position_ms);
        self.player
            .seek(position, gst::SeekFlags::FLUSH | gst::SeekFlags::KEY_UNIT)
            .map_err(|e| {
                AppError::Streaming(crate::core::errors::StreamingError::SeekFailed(
                    e.to_string(),
                ))
            })?;
        Ok(())
    }

    /// Set volume (0.0 - 1.0)
    pub fn set_volume(&mut self, volume: f32) -> Result<(), AppError> {
        self.player.set_volume(volume as f64).map_err(|e| {
            AppError::Streaming(crate::core::errors::StreamingError::PlaybackFailed(
                e.to_string(),
            ))
        })?;
        Ok(())
    }

    /// Set mute
    pub fn set_mute(&mut self, mute: bool) -> Result<(), AppError> {
        self.player.set_mute(mute).map_err(|e| {
            AppError::Streaming(crate::core::errors::StreamingError::PlaybackFailed(
                e.to_string(),
            ))
        })?;
        Ok(())
    }

    /// Set playback rate
    pub fn set_speed(&mut self, speed: f32) -> Result<(), AppError> {
        self.player.set_playback_rate(speed as f64).map_err(|e| {
            AppError::Streaming(crate::core::errors::StreamingError::PlaybackFailed(
                e.to_string(),
            ))
        })?;
        Ok(())
    }

    /// Select subtitle track
    pub fn select_subtitle_track(&mut self, index: Option<usize>) -> Result<(), AppError> {
        match index {
            Some(i) => self.player.select_subtitle_stream(i as u32),
            None => self.player.select_subtitle_stream(u32::MAX),
        }
        .map_err(|e| {
            AppError::Streaming(crate::core::errors::StreamingError::Subtitle(e.to_string()))
        })?;
        Ok(())
    }

    /// Select audio track
    pub fn select_audio_track(&mut self, index: Option<usize>) -> Result<(), AppError> {
        match index {
            Some(i) => self.player.select_audio_stream(i as u32),
            None => return Ok(()),
        }
        .map_err(|e| {
            AppError::Streaming(crate::core::errors::StreamingError::AudioTrack(
                e.to_string(),
            ))
        })?;
        Ok(())
    }

    /// Set video window handle for rendering
    pub fn set_video_window_handle(
        &mut self,
        handle: gst_video::VideoOverlayHandle,
    ) -> Result<(), AppError> {
        if let Some(sink) = &self.video_sink {
            if let Ok(overlay) = sink.dynamic_cast::<gst_video::VideoOverlay>() {
                overlay.set_window_handle(handle);
                overlay.set_render_rectangle(0, 0, 1920, 1080); // Will be updated on resize
            }
        }
        Ok(())
    }

    /// Resize video render area
    pub fn resize_video(&mut self, width: i32, height: i32) {
        if let Some(sink) = &self.video_sink {
            if let Ok(overlay) = sink.dynamic_cast::<gst_video::VideoOverlay>() {
                overlay.set_render_rectangle(0, 0, width, height);
            }
        }
    }

    /// Get current position
    pub fn current_position(&self) -> Option<u64> {
        self.player.current_position().map(|t| t.mseconds())
    }

    /// Get duration
    pub fn duration(&self) -> Option<u64> {
        self.player.duration().map(|t| t.mseconds())
    }

    /// Check if playing
    pub fn is_playing(&self) -> bool {
        matches!(*self.current_state.lock().unwrap(), gst::State::Playing)
    }

    /// Get available subtitle tracks
    pub fn subtitle_tracks(&self) -> Vec<crate::models::SubtitleTrack> {
        let subtitles = self.available_subtitles.lock().unwrap();
        subtitles
            .iter()
            .map(|s| crate::models::SubtitleTrack {
                id: s.index.to_string(),
                language: s.language.clone(),
                language_name: s.language_code.clone(),
                url: String::new(), // Internal tracks don't have URLs
                format: match s.format.as_str() {
                    "subtitle/x-srt" => crate::models::SubtitleFormat::Srt,
                    "subtitle/x-webvtt" => crate::models::SubtitleFormat::WebVtt,
                    _ => crate::models::SubtitleFormat::Srt,
                },
                is_default: s.is_default,
                is_forced: s.is_forced,
                is_sdh: s.is_sdh,
            })
            .collect()
    }

    /// Get available audio tracks
    pub fn audio_tracks(&self) -> Vec<crate::models::AudioTrack> {
        let audio = self.available_audio.lock().unwrap();
        audio
            .iter()
            .map(|a| crate::models::AudioTrack {
                id: a.index.to_string(),
                language: a.language.clone(),
                language_name: a.language_code.clone(),
                codec: a.codec.clone(),
                channels: a.channels,
                bitrate: a.bitrate,
                is_default: a.is_default,
                is_original: a.is_original,
                is_audio_description: a.is_audio_description,
            })
            .collect()
    }
}

impl Drop for GstPlayer {
    fn drop(&mut self) {
        if let Some(id) = self.bus_watch_id.take() {
            id.remove();
        }
        let _ = self.player.stop();
    }
}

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
            .property("sync", true)
            .build()
            .map_err(|_| {
                AppError::Streaming(crate::core::errors::StreamingError::VideoSink(
                    "Failed to create d3d11videosink. Ensure GStreamer is installed with d3d11 plugin.".to_string()
                ))
            })?;

        #[cfg(target_os = "linux")]
        let sink = {
            // Try Wayland first, then X11, then GL
            let wayland_sink = gst::ElementFactory::make("waylandsink")
                .name("video-sink")
                .property("sync", true)
                .build();

            match wayland_sink {
                Ok(s) => s,
                Err(_) => {
                    // Try glimagesink for X11/Wayland
                    let gl_sink = gst::ElementFactory::make("glimagesink")
                        .name("video-sink")
                        .property("sync", true)
                        .build();
                    match gl_sink {
                        Ok(s) => s,
                        Err(_) => {
                            // Fallback to xvimagesink for X11
                            gst::ElementFactory::make("xvimagesink")
                                .name("video-sink")
                                .property("sync", true)
                                .build()
                                .map_err(|_| {
                                    AppError::Streaming(crate::core::errors::StreamingError::VideoSink(
                                        "Failed to create video sink. Tried waylandsink, glimagesink, xvimagesink.".to_string()
                                    ))
                                })?
                        }
                    }
                }
            }
        };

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
            Err(AppError::Streaming(
                crate::core::errors::StreamingError::VideoSink(
                    "Element does not implement VideoOverlay".to_string(),
                ),
            ))
        }
    }

    /// Resize the video render area
    pub fn resize(&self, width: i32, height: i32) {
        if let Ok(overlay) = self.element.dynamic_cast::<gst_video::VideoOverlay>() {
            overlay.set_render_rectangle(0, 0, width, height);
        }
    }

    /// Get the underlying GStreamer element
    pub fn element(&self) -> &gst::Element {
        &self.element
    }

    /// Force redraw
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

/// Hardware acceleration detection
pub fn detect_hardware_acceleration() -> HwAccelInfo {
    let mut info = HwAccelInfo::default();

    #[cfg(target_os = "linux")]
    {
        if std::path::Path::new("/dev/dri/renderD128").exists() {
            info.vaapi = true;
        }
        if std::path::Path::new("/dev/nvidia0").exists() {
            info.nvdec = true;
        }
    }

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

    gst::init().map_err(|e| {
        AppError::Streaming(crate::core::errors::StreamingError::GStreamerInit(
            e.to_string(),
        ))
    })?;

    Ok(())
}

/// Get GStreamer version
pub fn gstreamer_version() -> (u32, u32, u32) {
    let version = gst::version();
    (version.0, version.1, version.2)
}

/// Check if required plugins are available
pub fn check_required_plugins() -> Vec<String> {
    let required = [
        "playbin",
        "uridecodebin",
        "hlsdemux",
        "dashdemux",
        "srtparse",
        "webvttparse",
        "subtitleoverlay",
        "audioconvert",
        "videoconvert",
    ];

    let registry = gst::Registry::get();
    let mut missing = Vec::new();

    for plugin_name in &required {
        if registry.find_plugin(plugin_name).is_none() {
            missing.push(plugin_name.to_string());
        }
    }

    missing
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_hw_accel_detection() {
        let info = detect_hardware_acceleration();
        let _ = info.best_available();
    }

    #[test]
    fn test_gstreamer_version() {
        let version = gstreamer_version();
        assert!(version.0 > 0);
    }

    #[test]
    fn test_check_plugins() {
        // This will only work if GStreamer is installed
        let _ = check_required_plugins();
    }
}
