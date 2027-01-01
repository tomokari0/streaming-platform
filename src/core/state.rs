//! Global application state management

use std::collections::HashMap;
use std::sync::{Arc, RwLock};

use parking_lot::RwLock as ParkingRwLock;
use serde::{Deserialize, Serialize};
use tracing::{debug, info};
use uuid::Uuid;

use crate::core::errors::AppResult;
use crate::models::{Category, MediaItem, User};

/// Thread-safe global application state
#[derive(Debug, Clone)]
pub struct AppState {
    inner: Arc<InnerState>,
}

#[derive(Debug)]
struct InnerState {
    user_session: ParkingRwLock<Option<UserSession>>,
    categories: ParkingRwLock<Vec<Category>>,
    featured_content: ParkingRwLock<Vec<MediaItem>>,
    continue_watching: ParkingRwLock<Vec<MediaItem>>,
    my_list: ParkingRwLock<Vec<MediaItem>>,
    history: ParkingRwLock<Vec<MediaItem>>,
    ui_state: ParkingRwLock<UiState>,
    playback_state: ParkingRwLock<PlaybackState>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct UserSession {
    pub uid: String,
    pub email: String,
    pub display_name: String,
    pub photo_url: Option<String>,
    pub access_token: String,
    pub refresh_token: String,
    pub id_token: String,
    pub expires_at: i64, // Unix timestamp in seconds
    pub is_anonymous: bool,
}

impl UserSession {
    pub fn is_expired(&self) -> bool {
        let now = chrono::Utc::now().timestamp();
        now >= self.expires_at - 60 // 60 second buffer
    }

    pub fn is_valid(&self) -> bool {
        !self.access_token.is_empty() && !self.is_expired()
    }
}

#[derive(Debug, Clone, Serialize, Deserialize, Default)]
pub struct UiState {
    pub current_screen: Screen,
    pub sidebar_open: bool,
    pub search_query: String,
    pub selected_category: Option<String>,
    pub theme_mode: ThemeMode,
    pub loading: bool,
    pub error: Option<String>,
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq, Hash)]
#[serde(rename_all = "snake_case")]
pub enum Screen {
    Login,
    Register,
    PasswordReset,
    Home,
    Browse,
    Detail { media_id: String },
    Player { media_id: String },
    History,
    MyList,
    Profile,
    Settings,
}

impl Default for Screen {
    fn default() -> Self {
        Screen::Login
    }
}

#[derive(Debug, Clone, Serialize, Deserialize, Default)]
#[serde(rename_all = "lowercase")]
pub enum ThemeMode {
    #[default]
    Dark,
    Light,
    System,
}

#[derive(Debug, Clone, Serialize, Deserialize, Default)]
pub struct PlaybackState {
    pub current_media_id: Option<String>,
    pub position: u64, // milliseconds
    pub duration: u64, // milliseconds
    pub volume: f32,
    pub is_playing: bool,
    pub is_muted: bool,
    pub playback_speed: f32,
    pub selected_subtitle_track: Option<usize>,
    pub selected_audio_track: Option<usize>,
    pub fullscreen: bool,
}

impl Default for AppState {
    fn default() -> Self {
        Self {
            inner: Arc::new(InnerState {
                user_session: ParkingRwLock::new(None),
                categories: ParkingRwLock::new(Vec::new()),
                featured_content: ParkingRwLock::new(Vec::new()),
                continue_watching: ParkingRwLock::new(Vec::new()),
                my_list: ParkingRwLock::new(Vec::new()),
                history: ParkingRwLock::new(Vec::new()),
                ui_state: ParkingRwLock::new(UiState::default()),
                playback_state: ParkingRwLock::new(PlaybackState::default()),
            }),
        }
    }
}

impl AppState {
    pub fn new() -> Self {
        Self::default()
    }

    // === User Session ===

    pub fn set_user_session(&self, session: UserSession) {
        info!("User session set for: {}", session.email);
        *self.inner.user_session.write() = Some(session);
    }

    pub fn clear_user_session(&self) {
        info!("User session cleared");
        *self.inner.user_session.write() = None;
    }

    pub fn user_session(&self) -> Option<UserSession> {
        self.inner.user_session.read().clone()
    }

    pub fn is_authenticated(&self) -> bool {
        self.inner
            .user_session
            .read()
            .as_ref()
            .map(|s| s.is_valid())
            .unwrap_or(false)
    }

    pub fn current_user(&self) -> Option<User> {
        self.inner.user_session.read().as_ref().map(|s| User {
            uid: s.uid.clone(),
            display_name: s.display_name.clone(),
            email: s.email.clone(),
            photo_url: s.photo_url.clone(),
            role: "user".to_string(),
            created_at: chrono::Utc::now(),
            last_login: chrono::Utc::now(),
        })
    }

    pub fn access_token(&self) -> Option<String> {
        self.inner
            .user_session
            .read()
            .as_ref()
            .map(|s| s.access_token.clone())
    }

    pub fn id_token(&self) -> Option<String> {
        self.inner
            .user_session
            .read()
            .as_ref()
            .map(|s| s.id_token.clone())
    }

    pub fn refresh_token(&self) -> Option<String> {
        self.inner
            .user_session
            .read()
            .as_ref()
            .map(|s| s.refresh_token.clone())
    }

    pub fn update_tokens(&self, access_token: String, id_token: String, expires_in: i64) {
        let mut session = self.inner.user_session.write();
        if let Some(ref mut s) = *session {
            s.access_token = access_token;
            s.id_token = id_token;
            s.expires_at = chrono::Utc::now().timestamp() + expires_in;
            debug!("Tokens updated, expires at: {}", s.expires_at);
        }
    }

    // === Categories ===

    pub fn set_categories(&self, categories: Vec<Category>) {
        debug!("Categories updated: {} items", categories.len());
        *self.inner.categories.write() = categories;
    }

    pub fn categories(&self) -> Vec<Category> {
        self.inner.categories.read().clone()
    }

    pub fn active_categories(&self) -> Vec<Category> {
        self.inner
            .categories
            .read()
            .iter()
            .filter(|c| c.is_active)
            .cloned()
            .collect()
    }

    pub fn featured_categories(&self) -> Vec<Category> {
        self.inner
            .categories
            .read()
            .iter()
            .filter(|c| c.is_featured && c.is_active)
            .cloned()
            .collect()
    }

    pub fn get_category(&self, id: &str) -> Option<Category> {
        self.inner
            .categories
            .read()
            .iter()
            .find(|c| c.id == id)
            .cloned()
    }

    // === Content ===

    pub fn set_featured_content(&self, items: Vec<MediaItem>) {
        *self.inner.featured_content.write() = items;
    }

    pub fn featured_content(&self) -> Vec<MediaItem> {
        self.inner.featured_content.read().clone()
    }

    pub fn set_continue_watching(&self, items: Vec<MediaItem>) {
        *self.inner.continue_watching.write() = items;
    }

    pub fn continue_watching(&self) -> Vec<MediaItem> {
        self.inner.continue_watching.read().clone()
    }

    pub fn add_to_continue_watching(&self, item: MediaItem) {
        let mut list = self.inner.continue_watching.write();
        list.retain(|i| i.id != item.id);
        list.insert(0, item);
        if list.len() > 20 {
            list.truncate(20);
        }
    }

    pub fn set_my_list(&self, items: Vec<MediaItem>) {
        *self.inner.my_list.write() = items;
    }

    pub fn my_list(&self) -> Vec<MediaItem> {
        self.inner.my_list.read().clone()
    }

    pub fn add_to_my_list(&self, item: MediaItem) {
        let mut list = self.inner.my_list.write();
        if !list.iter().any(|i| i.id == item.id) {
            list.insert(0, item);
        }
    }

    pub fn remove_from_my_list(&self, media_id: &str) {
        let mut list = self.inner.my_list.write();
        list.retain(|i| i.id != media_id);
    }

    pub fn is_in_my_list(&self, media_id: &str) -> bool {
        self.inner.my_list.read().iter().any(|i| i.id == media_id)
    }

    pub fn set_history(&self, items: Vec<MediaItem>) {
        *self.inner.history.write() = items;
    }

    pub fn history(&self) -> Vec<MediaItem> {
        self.inner.history.read().clone()
    }

    pub fn add_to_history(&self, item: MediaItem) {
        let mut list = self.inner.history.write();
        list.retain(|i| i.id != item.id);
        list.insert(0, item);
        if list.len() > 100 {
            list.truncate(100);
        }
    }

    // === UI State ===

    pub fn ui_state(&self) -> UiState {
        self.inner.ui_state.read().clone()
    }

    pub fn set_screen(&self, screen: Screen) {
        debug!("Screen changed to: {:?}", screen);
        self.inner.ui_state.write().current_screen = screen;
    }

    pub fn current_screen(&self) -> Screen {
        self.inner.ui_state.read().current_screen.clone()
    }

    pub fn set_sidebar_open(&self, open: bool) {
        self.inner.ui_state.write().sidebar_open = open;
    }

    pub fn set_search_query(&self, query: String) {
        self.inner.ui_state.write().search_query = query;
    }

    pub fn set_selected_category(&self, category_id: Option<String>) {
        self.inner.ui_state.write().selected_category = category_id;
    }

    pub fn set_theme_mode(&self, theme: ThemeMode) {
        self.inner.ui_state.write().theme_mode = theme;
    }

    pub fn set_loading(&self, loading: bool) {
        self.inner.ui_state.write().loading = loading;
    }

    pub fn set_error(&self, error: Option<String>) {
        self.inner.ui_state.write().error = error;
    }

    // === Playback State ===

    pub fn playback_state(&self) -> PlaybackState {
        self.inner.playback_state.read().clone()
    }

    pub fn set_current_media(&self, media_id: Option<String>) {
        let mut state = self.inner.playback_state.write();
        state.current_media_id = media_id;
        state.position = 0;
        state.duration = 0;
    }

    pub fn update_playback_position(&self, position: u64, duration: u64) {
        let mut state = self.inner.playback_state.write();
        state.position = position;
        state.duration = duration;
    }

    pub fn set_playing(&self, playing: bool) {
        self.inner.playback_state.write().is_playing = playing;
    }

    pub fn set_volume(&self, volume: f32) {
        self.inner.playback_state.write().volume = volume.clamp(0.0, 1.0);
    }

    pub fn set_muted(&self, muted: bool) {
        self.inner.playback_state.write().is_muted = muted;
    }

    pub fn set_playback_speed(&self, speed: f32) {
        self.inner.playback_state.write().playback_speed = speed.clamp(0.25, 4.0);
    }

    pub fn set_subtitle_track(&self, track: Option<usize>) {
        self.inner.playback_state.write().selected_subtitle_track = track;
    }

    pub fn set_audio_track(&self, track: Option<usize>) {
        self.inner.playback_state.write().selected_audio_track = track;
    }

    pub fn set_fullscreen(&self, fullscreen: bool) {
        self.inner.playback_state.write().fullscreen = fullscreen;
    }

    // === Utility ===

    pub fn clear_all(&self) {
        self.clear_user_session();
        *self.inner.categories.write() = Vec::new();
        *self.inner.featured_content.write() = Vec::new();
        *self.inner.continue_watching.write() = Vec::new();
        *self.inner.my_list.write() = Vec::new();
        *self.inner.history.write() = Vec::new();
        *self.inner.ui_state.write() = UiState::default();
        *self.inner.playback_state.write() = PlaybackState::default();
        info!("All state cleared");
    }
}

/// Global state instance
static GLOBAL_STATE: OnceLock<AppState> = OnceLock::new();

use std::sync::OnceLock;

pub fn global_state() -> &'static AppState {
    GLOBAL_STATE.get_or_init(AppState::new)
}

pub fn init_state() -> &'static AppState {
    global_state()
}
