//! UI module - Slint-based user interface

pub mod components;
pub mod controllers;
pub mod navigation;
pub mod platform;
pub mod screens;
pub mod themes;

slint::include_modules!();

use slint::{ComponentHandle, Weak};
use std::rc::Rc;
use std::sync::Arc;

use crate::auth::AuthService;
use crate::core::errors::AppResult;
use crate::core::{AppState, Screen, ThemeMode};
use crate::database::DatabaseService;
use crate::services::Services;
use crate::streaming::StreamingService;
use crate::ui::controllers::UiController;

/// UI state wrapper for Slint integration
pub struct Ui {
    app_window: Rc<MainWindow>,
    state: &'static AppState,
    ui_controller: Arc<UiController>,
}

impl Ui {
    pub fn new(
        state: &'static AppState,
        auth_service: Arc<AuthService>,
        database_service: Arc<DatabaseService>,
        streaming_service: Arc<StreamingService>,
        services: Arc<Services>,
    ) -> AppResult<Self> {
        let app_window = MainWindow::new()?;

        // Create UI controller
        let ui_controller = Arc::new(UiController::new(
            state,
            auth_service,
            database_service,
            streaming_service,
            services,
        ));

        let ui = Self {
            app_window: Rc::new(app_window),
            state,
            ui_controller,
        };

        ui.setup_callbacks();
        ui.apply_theme();

        Ok(ui)
    }

    fn setup_callbacks(&self) {
        let weak = self.app_window.as_weak();
        let state = self.state;
        let ui_controller = self.ui_controller.clone();

        // Navigation callbacks
        self.app_window.on_navigate(move |screen| {
            if let Some(window) = weak.upgrade() {
                state.set_screen(screen.into());
                window.set_current_screen(screen);
            }
        });

        self.app_window.on_toggle_sidebar(move || {
            if let Some(window) = weak.upgrade() {
                let open = !window.get_sidebar_open();
                window.set_sidebar_open(open);
                state.set_sidebar_open(open);
            }
        });

        self.app_window.on_logout(move || {
            state.clear_user_session();
            if let Some(window) = weak.upgrade() {
                window.set_current_screen(Screen::Login);
                state.set_screen(Screen::Login);
            }
        });

        // Auth screen callbacks - these will be handled by controllers
        // The actual implementation connects through the controller
        self.app_window
            .on_login_email(move |email, password, remember| {
                let controller = ui_controller.auth();
                let email_str = email.to_string();
                let password_str = password.to_string();
                let remember_bool = remember;
                tokio::spawn(async move {
                    if let Err(e) = controller
                        .login_email(email_str, password_str, remember_bool)
                        .await
                    {
                        tracing::error!("Login error: {}", e);
                    }
                });
            });

        self.app_window.on_login_google(move || {
            let controller = ui_controller.auth();
            tokio::spawn(async move {
                if let Err(e) = controller.login_google().await {
                    tracing::error!("Google login error: {}", e);
                }
            });
        });

        self.app_window.on_go_to_register(move || {
            if let Some(window) = weak.upgrade() {
                window.set_current_screen(Screen::Register);
                state.set_screen(Screen::Register);
            }
        });

        self.app_window.on_go_to_forgot_password(move || {
            if let Some(window) = weak.upgrade() {
                window.set_current_screen(Screen::PasswordReset);
                state.set_screen(Screen::PasswordReset);
            }
        });

        self.app_window
            .on_register(move |email, password, display_name, terms| {
                let controller = ui_controller.auth();
                let email_str = email.to_string();
                let password_str = password.to_string();
                let display_name_str = display_name.to_string();
                let terms_bool = terms;
                tokio::spawn(async move {
                    if let Err(e) = controller
                        .register(email_str, password_str, display_name_str, terms_bool)
                        .await
                    {
                        tracing::error!("Register error: {}", e);
                    }
                });
            });

        self.app_window.on_go_to_login(move || {
            if let Some(window) = weak.upgrade() {
                window.set_current_screen(Screen::Login);
                state.set_screen(Screen::Login);
            }
        });

        self.app_window.on_reset_password(move |email| {
            let controller = ui_controller.auth();
            let email_str = email.to_string();
            tokio::spawn(async move {
                if let Err(e) = controller.reset_password(email_str).await {
                    tracing::error!("Password reset error: {}", e);
                }
            });
        });

        // Player callbacks
        self.app_window.on_play_pause(move || {
            let controller = ui_controller.player();
            tokio::spawn(async move {
                if let Err(e) = controller.toggle_play_pause().await {
                    tracing::error!("Play/pause error: {}", e);
                }
            });
        });

        self.app_window.on_seek(move |pos| {
            let controller = ui_controller.player();
            tokio::spawn(async move {
                if let Err(e) = controller.seek(pos).await {
                    tracing::error!("Seek error: {}", e);
                }
            });
        });

        self.app_window.on_set_volume(move |vol| {
            let controller = ui_controller.player();
            tokio::spawn(async move {
                if let Err(e) = controller.set_volume(vol).await {
                    tracing::error!("Volume error: {}", e);
                }
            });
        });

        self.app_window.on_toggle_mute(move || {
            let controller = ui_controller.player();
            tokio::spawn(async move {
                if let Err(e) = controller.toggle_mute().await {
                    tracing::error!("Mute error: {}", e);
                }
            });
        });

        self.app_window.on_set_speed(move |speed| {
            let controller = ui_controller.player();
            tokio::spawn(async move {
                if let Err(e) = controller.set_speed(speed).await {
                    tracing::error!("Speed error: {}", e);
                }
            });
        });

        self.app_window.on_set_subtitle_track(move |idx| {
            let controller = ui_controller.player();
            let track = if idx >= 0 { Some(idx as usize) } else { None };
            tokio::spawn(async move {
                if let Err(e) = controller.set_subtitle_track(track).await {
                    tracing::error!("Subtitle track error: {}", e);
                }
            });
        });

        self.app_window.on_set_audio_track(move |idx| {
            let controller = ui_controller.player();
            let track = if idx >= 0 { Some(idx as usize) } else { None };
            tokio::spawn(async move {
                if let Err(e) = controller.set_audio_track(track).await {
                    tracing::error!("Audio track error: {}", e);
                }
            });
        });

        self.app_window.on_toggle_fullscreen(move || {
            let controller = ui_controller.player();
            tokio::spawn(async move {
                if let Err(e) = controller.toggle_fullscreen().await {
                    tracing::error!("Fullscreen error: {}", e);
                }
            });
        });

        self.app_window.on_go_back(move || {
            let controller = ui_controller.navigation();
            tokio::spawn(async move {
                if let Err(e) = controller.go_back().await {
                    tracing::error!("Navigation back error: {}", e);
                }
            });
        });

        // Video area ready callback - called when the video area is ready for GStreamer
        self.app_window.on_video_area_ready(move || {
            let controller = ui_controller.player();
            let window = self.app_window.clone();
            tokio::spawn(async move {
                // Get the native window handle for the video area
                // This uses the platform module to get the handle from the Slint window
                match crate::ui::platform::VideoIntegration::get_handle_from_slint_window(
                    window.as_ref(),
                ) {
                    Ok(handle) => {
                        tracing::info!("Got native window handle for GStreamer video sink");
                        if let Err(e) = controller.set_video_window_handle(handle).await {
                            tracing::error!("Failed to set video window handle: {}", e);
                        }
                    }
                    Err(e) => {
                        tracing::error!("Failed to get native window handle: {}", e);
                    }
                }
            });
        });

        // Profile callbacks
        self.app_window
            .on_update_profile(move |display_name, photo_url| {
                let controller = ui_controller.profile();
                let name = display_name.to_string();
                let photo = if photo_url.is_empty() {
                    None
                } else {
                    Some(photo_url.to_string())
                };
                tokio::spawn(async move {
                    if let Err(e) = controller.update_profile(name, photo).await {
                        tracing::error!("Profile update error: {}", e);
                    }
                });
            });

        self.app_window.on_change_password(move || {
            let controller = ui_controller.profile();
            tokio::spawn(async move {
                if let Err(e) = controller
                    .change_password(String::new(), String::new())
                    .await
                {
                    tracing::error!("Change password error: {}", e);
                }
            });
        });

        self.app_window.on_sign_out(move || {
            let controller = ui_controller.profile();
            tokio::spawn(async move {
                if let Err(e) = controller.sign_out().await {
                    tracing::error!("Sign out error: {}", e);
                }
            });
        });

        // Settings callbacks
        self.app_window.on_update_settings(move || {
            let controller = ui_controller.settings();
            tokio::spawn(async move {
                if let Err(e) = controller.save_settings().await {
                    tracing::error!("Settings save error: {}", e);
                }
            });
        });

        self.app_window.on_clear_cache(move || {
            let controller = ui_controller.settings();
            tokio::spawn(async move {
                if let Err(e) = controller.clear_cache().await {
                    tracing::error!("Clear cache error: {}", e);
                }
            });
        });

        self.app_window.on_export_data(move || {
            let controller = ui_controller.settings();
            tokio::spawn(async move {
                if let Err(e) = controller.export_data().await {
                    tracing::error!("Export data error: {}", e);
                }
            });
        });
    }

    fn apply_theme(&self) {
        let theme = self.state.ui_state().theme_mode;
        let _ = theme;
    }

    pub fn run(&self) -> AppResult<()> {
        self.app_window.run()?;
        Ok(())
    }

    pub fn window(&self) -> &MainWindow {
        &self.app_window
    }

    pub fn update_user_info(&self, name: &str, email: &str, avatar: Option<&str>) {
        self.app_window.set_user_name(name.into());
        self.app_window.set_user_email(email.into());
        if let Some(avatar) = avatar {
            self.app_window.set_user_avatar(avatar.into());
        }
    }

    pub fn set_loading(&self, loading: bool) {
        self.app_window.set_loading(loading);
    }

    pub fn set_error(&self, error: Option<&str>) {
        if let Some(e) = error {
            self.app_window.set_global_error(e.into());
        } else {
            self.app_window.set_global_error("".into());
        }
    }

    pub fn show_toast(&self, message: &str, toast_type: &str) {
        self.app_window.set_show_toast(true);
        self.app_window.set_toast_message(message.into());
        self.app_window.set_toast_type(toast_type.into());

        // Auto-dismiss after duration
        let weak = self.app_window.as_weak();
        tokio::spawn(async move {
            tokio::time::sleep(tokio::time::Duration::from_secs(4)).await;
            if let Some(window) = weak.upgrade() {
                window.set_show_toast(false);
            }
        });
    }
}

/// Convert core Screen to Slint Screen
impl From<Screen> for MainWindowScreen {
    fn from(screen: Screen) -> Self {
        match screen {
            Screen::Login => MainWindowScreen::Login,
            Screen::Register => MainWindowScreen::Register,
            Screen::PasswordReset => MainWindowScreen::PasswordReset,
            Screen::Home => MainWindowScreen::Home,
            Screen::Browse => MainWindowScreen::Browse,
            Screen::Categories => MainWindowScreen::Categories,
            Screen::Detail { .. } => MainWindowScreen::Detail,
            Screen::Player { .. } => MainWindowScreen::Player,
            Screen::ContinueWatching => MainWindowScreen::ContinueWatching,
            Screen::MyList => MainWindowScreen::MyList,
            Screen::History => MainWindowScreen::History,
            Screen::Profile => MainWindowScreen::Profile,
            Screen::Settings => MainWindowScreen::Settings,
        }
    }
}

impl From<MainWindowScreen> for Screen {
    fn from(screen: MainWindowScreen) -> Self {
        match screen {
            MainWindowScreen::Login => Screen::Login,
            MainWindowScreen::Register => Screen::Register,
            MainWindowScreen::PasswordReset => Screen::PasswordReset,
            MainWindowScreen::Home => Screen::Home,
            MainWindowScreen::Browse => Screen::Browse,
            MainWindowScreen::Categories => Screen::Categories,
            MainWindowScreen::Detail => Screen::Detail {
                media_id: String::new(),
            },
            MainWindowScreen::Player => Screen::Player {
                media_id: String::new(),
            },
            MainWindowScreen::ContinueWatching => Screen::ContinueWatching,
            MainWindowScreen::MyList => Screen::MyList,
            MainWindowScreen::History => Screen::History,
            MainWindowScreen::Profile => Screen::Profile,
            MainWindowScreen::Settings => Screen::Settings,
        }
    }
}
