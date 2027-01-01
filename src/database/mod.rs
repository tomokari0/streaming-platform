//! Database module - Cloud Firestore via REST API

pub mod categories;
pub mod firestore_rest;
pub mod users;

use crate::core::config::AppConfig;
use crate::core::errors::AppError;
use crate::core::{AppResult, AppState};

/// Database service
pub struct DatabaseService {
    firestore: Arc<firestore_rest::FirestoreRestClient>,
    state: &'static AppState,
}

impl DatabaseService {
    pub fn new(state: &'static AppState, config: &AppConfig) -> AppResult<Self> {
        let firestore = Arc::new(firestore_rest::FirestoreRestClient::new(
            config.firebase.project_id.clone(),
            config.firebase.api_key.clone(),
        )?);

        Ok(Self { firestore, state })
    }

    /// Get Firestore client
    pub fn firestore(&self) -> &firestore_rest::FirestoreRestClient {
        &self.firestore
    }

    /// Load categories from Firestore
    pub async fn load_categories(&self) -> AppResult<()> {
        let access_token = self
            .state
            .access_token()
            .ok_or_else(|| AppError::Auth(crate::core::errors::AuthError::SessionExpired))?;

        let categories = self.firestore.list_categories(&access_token).await?;
        self.state.set_categories(categories);
        Ok(())
    }

    /// Get categories from local state
    pub fn categories(&self) -> Vec<crate::models::Category> {
        self.state.categories()
    }

    /// Get active categories
    pub fn active_categories(&self) -> Vec<crate::models::Category> {
        self.state.active_categories()
    }

    /// Get featured categories
    pub fn featured_categories(&self) -> Vec<crate::models::Category> {
        self.state.featured_categories()
    }
}

use std::sync::Arc;
