//! Cloud Firestore REST API client

use crate::core::errors::{AppError, DatabaseError, NetworkError};
use crate::models::Category;
use reqwest::{
    header::{HeaderMap, AUTHORIZATION, CONTENT_TYPE},
    Client,
};
use serde::{Deserialize, Serialize};
use std::time::Duration;
use tracing::{debug, error};
use url::Url;

/// Firestore REST API client
#[derive(Clone)]
pub struct FirestoreRestClient {
    client: Client,
    project_id: String,
    base_url: Url,
}

impl FirestoreRestClient {
    pub fn new(project_id: String, api_key: String) -> Result<Self, AppError> {
        if project_id.is_empty() {
            return Err(AppError::Database(DatabaseError::InvalidQuery(
                "Project ID is required".to_string(),
            )));
        }

        let base_url = Url::parse(&format!(
            "https://firestore.googleapis.com/v1/projects/{}/databases/(default)/documents",
            project_id
        ))
        .map_err(|e| AppError::Database(DatabaseError::InvalidQuery(e.to_string())))?;

        let client = Client::builder()
            .timeout(Duration::from_secs(30))
            .build()
            .map_err(|e| {
                AppError::Network(NetworkError::Http {
                    status: 0,
                    message: e.to_string(),
                })
            })?;

        Ok(Self {
            client,
            project_id,
            base_url,
        })
    }

    /// List categories
    pub async fn list_categories(&self, access_token: &str) -> Result<Vec<Category>, AppError> {
        let url = self.base_url.join("categories")?;

        let response = self.get_with_auth(url, access_token).await?;
        let firestore_response: FirestoreListResponse =
            response.json().await.map_err(|e| AppError::from(e))?;

        let categories = firestore_response
            .documents
            .into_iter()
            .filter_map(|doc| Category::from_firestore_doc(doc).ok())
            .collect();

        Ok(categories)
    }

    /// Get category by ID
    pub async fn get_category(
        &self,
        access_token: &str,
        category_id: &str,
    ) -> Result<Category, AppError> {
        let url = self.base_url.join(&format!("categories/{}", category_id))?;

        let response = self.get_with_auth(url, access_token).await?;
        let doc: FirestoreDocument = response.json().await.map_err(|e| AppError::from(e))?;

        Category::from_firestore_doc(doc)
    }

    /// Create category (admin only)
    pub async fn create_category(
        &self,
        access_token: &str,
        category: &Category,
    ) -> Result<Category, AppError> {
        let url = self.base_url.join("categories")?;

        let doc = category.to_firestore_doc();
        let request = FirestoreCreateRequest { fields: doc.fields };

        let response = self.post_with_auth(url, access_token, &request).await?;
        let doc: FirestoreDocument = response.json().await.map_err(|e| AppError::from(e))?;

        Category::from_firestore_doc(doc)
    }

    /// Update category (admin only)
    pub async fn update_category(
        &self,
        access_token: &str,
        category: &Category,
    ) -> Result<Category, AppError> {
        let url = self.base_url.join(&format!("categories/{}", category.id))?;

        let doc = category.to_firestore_doc();
        let request = FirestoreUpdateRequest {
            fields: doc.fields,
            update_mask: Some(UpdateMask {
                field_paths: vec![
                    "name".to_string(),
                    "description".to_string(),
                    "imageUrl".to_string(),
                    "isActive".to_string(),
                    "isFeatured".to_string(),
                    "order".to_string(),
                    "updatedAt".to_string(),
                ],
            }),
        };

        let response = self.patch_with_auth(url, access_token, &request).await?;
        let doc: FirestoreDocument = response.json().await.map_err(|e| AppError::from(e))?;

        Category::from_firestore_doc(doc)
    }

    /// Delete category (admin only)
    pub async fn delete_category(
        &self,
        access_token: &str,
        category_id: &str,
    ) -> Result<(), AppError> {
        let url = self.base_url.join(&format!("categories/{}", category_id))?;

        self.delete_with_auth(url, access_token).await?;
        Ok(())
    }

    /// Listen to real-time updates (not implemented in REST)
    pub async fn listen_categories(&self, _access_token: &str) -> Result<(), AppError> {
        // Real-time listeners require WebSocket/gRPC
        // Not available in REST API
        Err(AppError::Database(DatabaseError::InvalidQuery(
            "Real-time listeners not supported in REST API".to_string(),
        )))
    }

    // Internal HTTP methods

    async fn get_with_auth(
        &self,
        url: Url,
        access_token: &str,
    ) -> Result<reqwest::Response, AppError> {
        self.client
            .get(url)
            .header(AUTHORIZATION, format!("Bearer {}", access_token))
            .send()
            .await
            .map_err(|e| AppError::from(e))
            .and_then(|r| self.check_response(r).await)
    }

    async fn post_with_auth<T: Serialize>(
        &self,
        url: Url,
        access_token: &str,
        body: &T,
    ) -> Result<reqwest::Response, AppError> {
        self.client
            .post(url)
            .header(AUTHORIZATION, format!("Bearer {}", access_token))
            .header(CONTENT_TYPE, "application/json")
            .json(body)
            .send()
            .await
            .map_err(|e| AppError::from(e))
            .and_then(|r| self.check_response(r).await)
    }

    async fn patch_with_auth<T: Serialize>(
        &self,
        url: Url,
        access_token: &str,
        body: &T,
    ) -> Result<reqwest::Response, AppError> {
        self.client
            .patch(url)
            .header(AUTHORIZATION, format!("Bearer {}", access_token))
            .header(CONTENT_TYPE, "application/json")
            .json(body)
            .send()
            .await
            .map_err(|e| AppError::from(e))
            .and_then(|r| self.check_response(r).await)
    }

    async fn delete_with_auth(
        &self,
        url: Url,
        access_token: &str,
    ) -> Result<reqwest::Response, AppError> {
        self.client
            .delete(url)
            .header(AUTHORIZATION, format!("Bearer {}", access_token))
            .send()
            .await
            .map_err(|e| AppError::from(e))
            .and_then(|r| self.check_response(r).await)
    }

    async fn check_response(
        &self,
        response: reqwest::Response,
    ) -> Result<reqwest::Response, AppError> {
        let status = response.status();

        if status.is_success() {
            Ok(response)
        } else {
            let body = response.text().await.unwrap_or_default();
            error!("Firestore error: {} - {}", status, body);

            let error_code = match status.as_u16() {
                400 => "INVALID_ARGUMENT",
                401 => "UNAUTHENTICATED",
                403 => "PERMISSION_DENIED",
                404 => "NOT_FOUND",
                409 => "ALREADY_EXISTS",
                _ => "UNKNOWN",
            };

            Err(AppError::Database(DatabaseError::FirestoreApi {
                code: error_code.to_string(),
                message: body,
            }))
        }
    }
}

// Firestore document types

#[derive(Serialize, Deserialize, Debug)]
pub struct FirestoreValue {
    #[serde(rename = "stringValue")]
    pub string_value: Option<String>,
    #[serde(rename = "integerValue")]
    pub integer_value: Option<String>,
    #[serde(rename = "doubleValue")]
    pub double_value: Option<f64>,
    #[serde(rename = "booleanValue")]
    pub boolean_value: Option<bool>,
    #[serde(rename = "timestampValue")]
    pub timestamp_value: Option<String>,
    #[serde(rename = "nullValue")]
    pub null_value: Option<String>,
    #[serde(rename = "arrayValue")]
    pub array_value: Option<FirestoreArrayValue>,
    #[serde(rename = "mapValue")]
    pub map_value: Option<FirestoreMapValue>,
}

#[derive(Serialize, Deserialize, Debug)]
pub struct FirestoreArrayValue {
    pub values: Option<Vec<FirestoreValue>>,
}

#[derive(Serialize, Deserialize, Debug)]
pub struct FirestoreMapValue {
    pub fields: Option<std::collections::HashMap<String, FirestoreValue>>,
}

#[derive(Serialize, Deserialize, Debug)]
pub struct FirestoreDocument {
    pub name: String,
    pub fields: std::collections::HashMap<String, FirestoreValue>,
    #[serde(rename = "createTime")]
    pub create_time: Option<String>,
    #[serde(rename = "updateTime")]
    pub update_time: Option<String>,
}

#[derive(Deserialize, Debug)]
pub struct FirestoreListResponse {
    pub documents: Vec<FirestoreDocument>,
    #[serde(rename = "nextPageToken")]
    pub next_page_token: Option<String>,
}

#[derive(Serialize, Debug)]
pub struct FirestoreCreateRequest {
    pub fields: std::collections::HashMap<String, FirestoreValue>,
}

#[derive(Serialize, Debug)]
pub struct FirestoreUpdateRequest {
    pub fields: std::collections::HashMap<String, FirestoreValue>,
    #[serde(rename = "updateMask")]
    pub update_mask: Option<UpdateMask>,
}

#[derive(Serialize, Debug)]
pub struct UpdateMask {
    #[serde(rename = "fieldPaths")]
    pub field_paths: Vec<String>,
}

// Helper trait for Firestore conversion

impl Category {
    pub fn to_firestore_doc(&self) -> FirestoreDocument {
        use std::collections::HashMap;

        let mut fields = HashMap::new();
        fields.insert(
            "id".to_string(),
            FirestoreValue {
                string_value: Some(self.id.clone()),
                ..Default::default()
            },
        );
        fields.insert(
            "name".to_string(),
            FirestoreValue {
                string_value: Some(self.name.clone()),
                ..Default::default()
            },
        );
        fields.insert(
            "description".to_string(),
            FirestoreValue {
                string_value: Some(self.description.clone()),
                ..Default::default()
            },
        );

        if let Some(url) = &self.image_url {
            fields.insert(
                "imageUrl".to_string(),
                FirestoreValue {
                    string_value: Some(url.clone()),
                    ..Default::default()
                },
            );
        }

        fields.insert(
            "isActive".to_string(),
            FirestoreValue {
                boolean_value: Some(self.is_active),
                ..Default::default()
            },
        );
        fields.insert(
            "isFeatured".to_string(),
            FirestoreValue {
                boolean_value: Some(self.is_featured),
                ..Default::default()
            },
        );
        fields.insert(
            "order".to_string(),
            FirestoreValue {
                integer_value: Some(self.order.to_string()),
                ..Default::default()
            },
        );

        if let Some(created) = self.created_at {
            fields.insert(
                "createdAt".to_string(),
                FirestoreValue {
                    timestamp_value: Some(created.to_rfc3339()),
                    ..Default::default()
                },
            );
        }
        if let Some(updated) = self.updated_at {
            fields.insert(
                "updatedAt".to_string(),
                FirestoreValue {
                    timestamp_value: Some(updated.to_rfc3339()),
                    ..Default::default()
                },
            );
        }

        FirestoreDocument {
            name: format!(
                "projects/{}/databases/(default)/documents/categories/{}",
                "", self.id
            ),
            fields,
            create_time: None,
            update_time: None,
        }
    }

    pub fn from_firestore_doc(doc: FirestoreDocument) -> Result<Self, AppError> {
        let get_string =
            |fields: &std::collections::HashMap<String, FirestoreValue>,
             key: &str|
             -> Option<String> { fields.get(key).and_then(|v| v.string_value.clone()) };

        let get_bool =
            |fields: &std::collections::HashMap<String, FirestoreValue>, key: &str| -> bool {
                fields
                    .get(key)
                    .and_then(|v| v.boolean_value)
                    .unwrap_or(false)
            };

        let get_int =
            |fields: &std::collections::HashMap<String, FirestoreValue>, key: &str| -> i32 {
                fields
                    .get(key)
                    .and_then(|v| v.integer_value.as_ref())
                    .and_then(|s| s.parse().ok())
                    .unwrap_or(0)
            };

        let fields = doc.fields;

        // Extract ID from document name
        let id = doc.name.split('/').last().unwrap_or("").to_string();

        Ok(Self {
            id,
            name: get_string(&fields, "name").unwrap_or_default(),
            description: get_string(&fields, "description").unwrap_or_default(),
            image_url: get_string(&fields, "imageUrl"),
            is_active: get_bool(&fields, "isActive"),
            is_featured: get_bool(&fields, "isFeatured"),
            order: get_int(&fields, "order"),
            created_at: get_string(&fields, "createdAt")
                .and_then(|s| chrono::DateTime::parse_from_rfc3339(&s).ok())
                .map(|dt| dt.with_timezone(&chrono::Utc)),
            updated_at: get_string(&fields, "updatedAt")
                .and_then(|s| chrono::DateTime::parse_from_rfc3339(&s).ok())
                .map(|dt| dt.with_timezone(&chrono::Utc)),
        })
    }
}

impl Default for FirestoreValue {
    fn default() -> Self {
        Self {
            string_value: None,
            integer_value: None,
            double_value: None,
            boolean_value: None,
            timestamp_value: None,
            null_value: None,
            array_value: None,
            map_value: None,
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_category_firestore_conversion() {
        let category = Category::new(
            "test-category".to_string(),
            "Test Category".to_string(),
            "A test category".to_string(),
        );

        let doc = category.to_firestore_doc();
        assert!(doc.fields.contains_key("name"));
        assert!(doc.fields.contains_key("isActive"));

        let restored = Category::from_firestore_doc(doc).unwrap();
        assert_eq!(restored.id, "test-category");
        assert_eq!(restored.name, "Test Category");
    }
}
