//! Navigation management for the application

use crate::core::errors::AppResult;
use crate::core::{AppState, Screen};

/// Navigation controller
pub struct Navigation {
    state: &'static AppState,
}

impl Navigation {
    pub fn new(state: &'static AppState) -> Self {
        Self { state }
    }

    /// Navigate to a screen
    pub fn navigate(&self, screen: Screen) {
        self.state.set_screen(screen.clone());
        tracing::debug!("Navigated to: {:?}", screen);
    }

    /// Navigate to home
    pub fn go_home(&self) {
        self.navigate(Screen::Home);
    }

    /// Navigate to browse/explore
    pub fn go_browse(&self) {
        self.navigate(Screen::Browse);
    }

    /// Navigate to content detail
    pub fn go_detail(&self, media_id: String) {
        self.navigate(Screen::Detail { media_id });
    }

    /// Navigate to player
    pub fn go_player(&self, media_id: String) {
        self.navigate(Screen::Player { media_id });
    }

    /// Navigate to history
    pub fn go_history(&self) {
        self.navigate(Screen::History);
    }

    /// Navigate to my list
    pub fn go_my_list(&self) {
        self.navigate(Screen::MyList);
    }

    /// Navigate to profile
    pub fn go_profile(&self) {
        self.navigate(Screen::Profile);
    }

    /// Navigate to settings
    pub fn go_settings(&self) {
        self.navigate(Screen::Settings);
    }

    /// Navigate to login
    pub fn go_login(&self) {
        self.navigate(Screen::Login);
    }

    /// Navigate to register
    pub fn go_register(&self) {
        self.navigate(Screen::Register);
    }

    /// Navigate to password reset
    pub fn go_password_reset(&self) {
        self.navigate(Screen::PasswordReset);
    }

    /// Get current screen
    pub fn current_screen(&self) -> Screen {
        self.state.current_screen()
    }

    /// Check if on auth screen
    pub fn is_auth_screen(&self) -> bool {
        matches!(
            self.current_screen(),
            Screen::Login | Screen::Register | Screen::PasswordReset
        )
    }

    /// Check if on main app screen (requires auth)
    pub fn is_main_screen(&self) -> bool {
        !self.is_auth_screen()
    }

    /// Go back (simplified - could implement history stack)
    pub fn go_back(&self) {
        let current = self.current_screen();
        let previous = match current {
            Screen::Detail { .. } | Screen::Player { .. } => Screen::Home,
            Screen::Browse => Screen::Home,
            Screen::History => Screen::Home,
            Screen::MyList => Screen::Home,
            Screen::Profile => Screen::Home,
            Screen::Settings => Screen::Home,
            Screen::Register | Screen::PasswordReset => Screen::Login,
            Screen::Login | Screen::Home => Screen::Home,
        };
        self.navigate(previous);
    }
}

/// Navigation guard for protected routes
pub struct NavigationGuard {
    navigation: Navigation,
}

impl NavigationGuard {
    pub fn new(state: &'static AppState) -> Self {
        Self {
            navigation: Navigation::new(state),
        }
    }

    /// Check if user can access current screen
    pub fn can_access(&self, screen: &Screen) -> bool {
        match screen {
            Screen::Login | Screen::Register | Screen::PasswordReset => true,
            _ => self.navigation.state.is_authenticated(),
        }
    }

    /// Redirect to login if not authenticated
    pub fn require_auth(&self, screen: &Screen) -> bool {
        if !self.can_access(screen) {
            self.navigation.go_login();
            false
        } else {
            true
        }
    }
}
