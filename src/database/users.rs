//! Users management via Firestore

use crate::core::errors::{AppError, DatabaseError};
use crate::core::{AppResult, AppState};
use crate::models::User;

/// Users service
pub struct UsersService {
    firestore: crate::database::firestore_rest::FirestoreRestClient,
    state: &'static AppState,
}

impl UsersService {
    pub fn new(
        firestore: crate::database::firestore_rest::FirestoreRestClient,
        state: &'static AppState,
    ) -> Self {
        Self { firestore, state }
    }

    /// Get current user profile
    pub fn current_user(&self) -> Option<User> {
        self.state.current_user()
    }

    /// Create or update user document in Firestore
    pub async fn upsert_user(&self, access_token: &str, user: &User) -> AppResult<()> {
        // Implementation would use Firestore REST API to create/update user document
        // For now, placeholder
        Ok(())
    }

    /// Get user by UID
    pub async fn get_user(&self, access_token: &str, uid: &str) -> AppResult<User> {
        // Fetch from Firestore
        Err(AppError::Database(DatabaseError::NotFound(format!(
            "User {} not found",
            uid
        ))))
    }

    /// Update user profile
    pub async fn update_profile(
        &self,
        access_token: &str,
        uid: &str,
        display_name: Option<String>,
        photo_url: Option<String>,
    ) -> AppResult<User> {
        // Update in Firestore
        Err(AppError::Database(DatabaseError::NotFound(format!(
            "User {} not found",
            uid
        ))))
    }

    /// Update last login timestamp
    pub async fn update_last_login(&self, access_token: &str, uid: &str) -> AppResult<()> {
        // Update in Firestore
        Ok(())
    }

    /// Get user's watch history
    pub async fn get_history(
        &self,
        access_token: &str,
        uid: &str,
    ) -> AppResult<Vec<crate::models::PlaybackProgress>> {
        // Fetch from Firestore subcollection
        Ok(Vec::new())
    }

    /// Add to watch history
    pub async fn add_to_history(
        &self,
        access_token: &str,
        uid: &str,
        progress: crate::models::PlaybackProgress,
    ) -> AppResult<()> {
        // Add to Firestore subcollection
        Ok(())
    }

    /// Get user's list (My List)
    pub async fn get_my_list(
        &self,
        access_token: &str,
        uid: &str,
    ) -> AppResult<Vec<crate::models::MyListItem>> {
        // Fetch from Firestore subcollection
        Ok(Vec::new())
    }

    /// Add to my list
    pub async fn add_to_my_list(
        &self,
        access_token: &str,
        uid: &str,
        media_id: &str,
    ) -> AppResult<()> {
        // Add to Firestore subcollection
        Ok(())
    }

    /// Remove from my list
    pub async fn remove_from_my_list(
        &self,
        access_token: &str,
        uid: &str,
        media_id: &str,
    ) -> AppResult<()> {
        // Remove from Firestore subcollection
        Ok(())
    }
}
