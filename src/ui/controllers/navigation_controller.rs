//! Navigation Controller - Handles screen navigation and routing

use crate::auth::AuthService;
use crate::core::{AppResult, AppState, Screen};
use crate::ui::toast_controller::ToastController;
use std::sync::Arc;
use tracing::{debug, info};

pub struct NavigationController {
    state: &'static AppState,
    auth_service: Arc<AuthService>,
    toast: Arc<ToastController>,
    navigation_stack: parking_lot::Mutex<Vec<Screen>>,
}

impl NavigationController {
    pub fn new(state: &'static AppState) -> Self {
        Self {
            state,
            auth_service: Arc::new(
                AuthService::new(state, &crate::core::config::AppConfig::default()).unwrap_or_else(
                    |_| {
                        // This is a placeholder - in real implementation, would be injected
                        AuthService::new(state, &crate::core::config::AppConfig::default()).unwrap()
                    },
                ),
            ),
            toast: Arc::new(ToastController::new(state)),
            navigation_stack: parking_lot::Mutex::new(Vec::new()),
        }
    }

    pub fn new_with_auth(state: &'static AppState, auth_service: Arc<AuthService>) -> Self {
        Self {
            state,
            auth_service,
            toast: Arc::new(ToastController::new(state)),
            navigation_stack: parking_lot::Mutex::new(Vec::new()),
        }
    }

    pub async fn setup_navigation_callbacks(&self) -> AppResult<()> {
        info!("Setting up navigation controller callbacks");
        Ok(())
    }

    /// Navigate to a screen with authentication check
    pub async fn navigate(&self, screen: Screen) -> AppResult<()> {
        debug!("Navigating to: {:?}", screen);

        // Check if screen requires authentication
        if self.requires_auth(&screen) && !self.state.is_authenticated() {
            debug!("Screen requires auth, redirecting to login");
            self.state.set_screen(Screen::Login);
            self.toast
                .show("Inicia sesión para acceder", "warning")
                .await;
            return Ok(());
        }

        // Add to navigation stack
        let current = self.state.current_screen();
        if current != screen {
            self.navigation_stack.lock().push(current);
        }

        self.state.set_screen(screen.clone());
        Ok(())
    }

    /// Navigate back
    pub async fn go_back(&self) -> AppResult<()> {
        let mut stack = self.navigation_stack.lock();

        if let Some(previous) = stack.pop() {
            debug!("Going back to: {:?}", previous);
            self.state.set_screen(previous);
        } else {
            // Default to home
            debug!("No history, going to home");
            self.state.set_screen(Screen::Home);
        }

        Ok(())
    }

    /// Navigate to home
    pub async fn go_home(&self) -> AppResult<()> {
        self.navigate(Screen::Home).await
    }

    /// Navigate to browse
    pub async fn go_browse(&self) -> AppResult<()> {
        self.navigate(Screen::Browse).await
    }

    /// Navigate to detail
    pub async fn go_detail(&self, media_id: String) -> AppResult<()> {
        self.navigate(Screen::Detail { media_id }).await
    }

    /// Navigate to player
    pub async fn go_player(&self, media_id: String) -> AppResult<()> {
        self.navigate(Screen::Player { media_id }).await
    }

    /// Navigate to login
    pub async fn go_login(&self) -> AppResult<()> {
        self.navigate(Screen::Login).await
    }

    /// Navigate to register
    pub async fn go_register(&self) -> AppResult<()> {
        self.navigate(Screen::Register).await
    }

    /// Navigate to password reset
    pub async fn go_password_reset(&self) -> AppResult<()> {
        self.navigate(Screen::PasswordReset).await
    }

    /// Navigate to profile
    pub async fn go_profile(&self) -> AppResult<()> {
        self.navigate(Screen::Profile).await
    }

    /// Navigate to settings
    pub async fn go_settings(&self) -> AppResult<()> {
        self.navigate(Screen::Settings).await
    }

    /// Navigate to my list
    pub async fn go_my_list(&self) -> AppResult<()> {
        self.navigate(Screen::MyList).await
    }

    /// Navigate to history
    pub async fn go_history(&self) -> AppResult<()> {
        self.navigate(Screen::History).await
    }

    /// Navigate to continue watching
    pub async fn go_continue_watching(&self) -> AppResult<()> {
        self.navigate(Screen::ContinueWatching).await
    }

    /// Navigate to categories
    pub async fn go_categories(&self) -> AppResult<()> {
        self.navigate(Screen::Categories).await
    }

    /// Get current screen
    pub fn current_screen(&self) -> Screen {
        self.state.current_screen()
    }

    /// Check if screen requires authentication
    fn requires_auth(&self, screen: &Screen) -> bool {
        matches!(
            screen,
            Screen::Home
                | Screen::Browse
                | Screen::Categories
                | Screen::Detail { .. }
                | Screen::Player { .. }
                | Screen::ContinueWatching
                | Screen::MyList
                | Screen::History
                | Screen::Profile
                | Screen::Settings
        )
    }

    /// Clear navigation stack
    pub fn clear_stack(&self) {
        self.navigation_stack.lock().clear();
    }

    /// Replace current screen without adding to stack
    pub async fn replace(&self, screen: Screen) -> AppResult<()> {
        self.state.set_screen(screen);
        Ok(())
    }
}
