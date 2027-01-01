//! Platform-specific video integration for Slint

use crate::core::errors::AppError;
use gstreamer_video as gst_video;
use raw_window_handle::{HasWindowHandle, WindowHandle};
use std::os::raw::c_void;

/// Platform-specific video integration
pub struct VideoIntegration;

impl VideoIntegration {
    /// Get the native window handle for the video area
    /// This must be called from the UI thread after the window is created
    pub fn get_video_window_handle() -> Result<gst_video::VideoOverlayHandle, AppError> {
        // This is a placeholder - the actual implementation needs access to the Slint window
        Err(AppError::Streaming(crate::core::errors::StreamingError::VideoSink(
            "get_video_window_handle() requires a window reference. Use get_handle_from_slint_window() instead.".to_string()
        )))
    }

    /// Get handle from Slint window directly
    /// This would be called from the UI callback when the video area is ready
    pub fn get_handle_from_slint_window(
        window: &slint::Window,
    ) -> Result<gst_video::VideoOverlayHandle, AppError> {
        // Slint provides access to the native window handle through the backend
        // We use the raw-window-handle crate to get the native handle

        let window_handle = window.window_handle().map_err(|e| {
            AppError::Streaming(crate::core::errors::StreamingError::VideoSink(format!(
                "Failed to get window handle: {}",
                e
            )))
        })?;

        match window_handle.as_raw() {
            raw_window_handle::RawWindowHandle::Win32(handle) => {
                // Windows HWND
                Ok(handle.hwnd.get() as gst_video::VideoOverlayHandle)
            }
            raw_window_handle::RawWindowHandle::Xlib(handle) => {
                // X11 XID
                Ok(handle.window as gst_video::VideoOverlayHandle)
            }
            raw_window_handle::RawWindowHandle::Wayland(handle) => {
                // Wayland surface
                Ok(handle.surface.as_ptr() as gst_video::VideoOverlayHandle)
            }
            _ => Err(AppError::Streaming(
                crate::core::errors::StreamingError::VideoSink(
                    "Unsupported window handle type".to_string(),
                ),
            )),
        }
    }
}

/// Video area manager for handling resize and redraw
pub struct VideoAreaManager {
    width: u32,
    height: u32,
}

impl VideoAreaManager {
    pub fn new() -> Self {
        Self {
            width: 0,
            height: 0,
        }
    }

    pub fn set_size(&mut self, width: u32, height: u32) {
        self.width = width;
        self.height = height;
    }

    pub fn get_size(&self) -> (u32, u32) {
        (self.width, self.height)
    }
}

impl Default for VideoAreaManager {
    fn default() -> Self {
        Self::new()
    }
}

/// Helper to create a platform-appropriate video sink element name
pub fn get_video_sink_element_name() -> &'static str {
    #[cfg(target_os = "windows")]
    return "d3d11videosink";

    #[cfg(target_os = "linux")]
    {
        // Check if Wayland
        if std::env::var("WAYLAND_DISPLAY").is_ok() {
            return "waylandsink";
        } else {
            return "glimagesink"; // Works on both X11 and Wayland with GL
        }
    }

    #[cfg(not(any(target_os = "windows", target_os = "linux")))]
    return "autovideosink";
}

/// Check if we're running on Wayland
pub fn is_wayland() -> bool {
    std::env::var("WAYLAND_DISPLAY").is_ok()
}

/// Check if we're running on X11
pub fn is_x11() -> bool {
    std::env::var("DISPLAY").is_ok() && !is_wayland()
}
