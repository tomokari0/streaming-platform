//! Categories management

use crate::core::errors::AppError;
use crate::core::{AppResult, AppState};
use crate::models::Category;

/// Categories service for managing content categories
pub struct CategoriesService {
    state: &'static AppState,
}

impl CategoriesService {
    pub fn new(state: &'static AppState) -> Self {
        Self { state }
    }

    /// Get all categories from local state
    pub fn all(&self) -> Vec<Category> {
        self.state.categories()
    }

    /// Get active categories only
    pub fn active(&self) -> Vec<Category> {
        self.state.active_categories()
    }

    /// Get featured categories
    pub fn featured(&self) -> Vec<Category> {
        self.state.featured_categories()
    }

    /// Get category by ID
    pub fn get(&self, id: &str) -> Option<Category> {
        self.state.get_category(id)
    }

    /// Update categories in state (called after Firestore sync)
    pub fn update(&self, categories: Vec<Category>) {
        self.state.set_categories(categories);
    }

    /// Sort categories by order field
    pub fn sorted(&self) -> Vec<Category> {
        let mut categories = self.active();
        categories.sort_by_key(|c| c.order);
        categories
    }
}

/// Admin categories operations (require admin role)
pub struct AdminCategoriesService {
    firestore: crate::database::firestore_rest::FirestoreRestClient,
    state: &'static AppState,
}

impl AdminCategoriesService {
    pub fn new(
        firestore: crate::database::firestore_rest::FirestoreRestClient,
        state: &'static AppState,
    ) -> Self {
        Self { firestore, state }
    }

    /// Create new category
    pub async fn create(&self, access_token: &str, category: Category) -> AppResult<Category> {
        let created = self
            .firestore
            .create_category(access_token, &category)
            .await?;
        self.refresh().await?;
        Ok(created)
    }

    /// Update existing category
    pub async fn update(&self, access_token: &str, category: Category) -> AppResult<Category> {
        let updated = self
            .firestore
            .update_category(access_token, &category)
            .await?;
        self.refresh().await?;
        Ok(updated)
    }

    /// Delete category
    pub async fn delete(&self, access_token: &str, category_id: &str) -> AppResult<()> {
        self.firestore
            .delete_category(access_token, category_id)
            .await?;
        self.refresh().await?;
        Ok(())
    }

    /// Reorder categories
    pub async fn reorder(&self, access_token: &str, categories: Vec<Category>) -> AppResult<()> {
        for (index, mut category) in categories.into_iter().enumerate() {
            category.order = index as i32;
            self.firestore
                .update_category(access_token, &category)
                .await?;
        }
        self.refresh().await?;
        Ok(())
    }

    /// Refresh categories from Firestore
    pub async fn refresh(&self) -> AppResult<()> {
        let access_token = self
            .state
            .access_token()
            .ok_or_else(|| AppError::Auth(crate::core::errors::AuthError::SessionExpired))?;

        let categories = self.firestore.list_categories(&access_token).await?;
        self.state.set_categories(categories);
        Ok(())
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::models::Category;

    #[test]
    fn test_categories_sorting() {
        let mut cat1 = Category::new("1".to_string(), "First".to_string(), "".to_string());
        cat1.order = 2;

        let mut cat2 = Category::new("2".to_string(), "Second".to_string(), "".to_string());
        cat2.order = 1;

        let categories = vec![cat1, cat2];
        let mut sorted = categories;
        sorted.sort_by_key(|c| c.order);

        assert_eq!(sorted[0].id, "2");
        assert_eq!(sorted[1].id, "1");
    }
}
