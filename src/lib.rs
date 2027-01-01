//! Streaming Platform - Native Desktop Streaming Application
//!
//! A cross-platform streaming platform built with Rust, Slint, GStreamer, and Firebase.

pub mod app;
pub mod auth;
pub mod core;
pub mod database;
pub mod models;
pub mod services;
pub mod streaming;
pub mod ui;

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_library_compiles() {
        // Just verify the library compiles
    }
}
