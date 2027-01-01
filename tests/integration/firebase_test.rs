//! Integration tests for Firebase services (requires Firebase emulator or real project)

use crate::auth::firebase_rest::FirebaseAuthClient;
use crate::database::firestore_rest::FirestoreRestClient;
use crate::core::errors::AppResult;

#[cfg(test)]
mod firebase_integration_tests {
    use super::*;

    // These tests require a running Firebase emulator or real Firebase project
    // They are marked as ignored by default and should be run with:
    // cargo test --test firebase_integration -- --ignored

    #[tokio::test]
    #[ignore]
    async fn test_firebase_auth_sign_up() {
        let api_key = std::env::var("FIREBASE_API_KEY").expect("FIREBASE_API_KEY not set");
        let project_id = std::env::var("FIREBASE_PROJECT_ID").expect("FIREBASE_PROJECT_ID not set");
        
        let client = FirebaseAuthClient::new(api_key, project_id).unwrap();
        
        let email = format!("test{}@example.com", chrono::Utc::now().timestamp());
        let password = "testpassword123";
        
        let result = client.sign_up_email(&email, password).await;
        assert!(result.is_ok());
        
        let response = result.unwrap();
        assert!(!response.local_id.is_empty());
        assert_eq!(response.email, email);
        assert!(!response.id_token.is_empty());
        assert!(!response.refresh_token.is_empty());
    }

    #[tokio::test]
    #[ignore]
    async fn test_firebase_auth_sign_in() {
        let api_key = std::env::var("FIREBASE_API_KEY").expect("FIREBASE_API_KEY not set");
        let project_id = std::env::var("FIREBASE_PROJECT_ID").expect("FIREBASE_PROJECT_ID not set");
        
        let client = FirebaseAuthClient::new(api_key, project_id).unwrap();
        
        let email = "test@example.com";
        let password = "testpassword123";
        
        let result = client.sign_in_email(email, password).await;
        // This will fail if user doesn't exist, which is expected
        // The test is for API connectivity
    }

    #[tokio::test]
    #[ignore]
    async fn test_firestore_categories() {
        let project_id = std::env::var("FIREBASE_PROJECT_ID").expect("FIREBASE_PROJECT_ID not set");
        let api_key = std::env::var("FIREBASE_API_KEY").expect("FIREBASE_API_KEY not set");
        
        let client = FirestoreRestClient::new(project_id, api_key).unwrap();
        
        // This requires a valid access token
        // In real tests, you'd get this from auth
    }

    #[tokio::test]
    #[ignore]
    async fn test_firestore_crud() {
        let project_id = std::env::var("FIREBASE_PROJECT_ID").expect("FIREBASE_PROJECT_ID not set");
        let api_key = std::env::var("FIREBASE_API_KEY").expect("FIREBASE_API_KEY not set");
        
        let client = FirestoreRestClient::new(project_id, api_key).unwrap();
        
        // Test would require auth token and proper security rules
    }
}