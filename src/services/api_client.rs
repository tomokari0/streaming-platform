//! API client with retry, timeout, and error handling

use crate::core::config::AppConfig;
use crate::core::errors::{AppError, NetworkError};
use reqwest::{header::HeaderMap, Client, RequestBuilder, Response};
use serde::{de::DeserializeOwned, Serialize};
use std::time::Duration;
use tracing::{debug, warn};

/// HTTP API client with built-in retry logic
pub struct ApiClient {
    client: Client,
    base_url: String,
    timeout: Duration,
    max_retries: u32,
    retry_base_delay: Duration,
}

impl ApiClient {
    pub fn new(config: &AppConfig) -> Result<Self, AppError> {
        let client = Client::builder()
            .timeout(Duration::from_secs(config.network.request_timeout_secs))
            .build()
            .map_err(|e| {
                AppError::Network(NetworkError::Http {
                    status: 0,
                    message: e.to_string(),
                })
            })?;

        Ok(Self {
            client,
            base_url: String::new(),
            timeout: Duration::from_secs(config.network.request_timeout_secs),
            max_retries: config.network.retry_attempts,
            retry_base_delay: Duration::from_millis(config.network.retry_base_delay_ms),
        })
    }

    pub fn set_base_url(&mut self, url: String) {
        self.base_url = url;
    }

    /// GET request with retry
    pub async fn get<T: DeserializeOwned>(&self, path: &str) -> Result<T, AppError> {
        let url = self.build_url(path);
        self.execute_with_retry(|| self.client.get(&url)).await
    }

    /// POST request with retry
    pub async fn post<T: DeserializeOwned, B: Serialize>(
        &self,
        path: &str,
        body: &B,
    ) -> Result<T, AppError> {
        let url = self.build_url(path);
        self.execute_with_retry(|| self.client.post(&url).json(body))
            .await
    }

    /// PUT request with retry
    pub async fn put<T: DeserializeOwned, B: Serialize>(
        &self,
        path: &str,
        body: &B,
    ) -> Result<T, AppError> {
        let url = self.build_url(path);
        self.execute_with_retry(|| self.client.put(&url).json(body))
            .await
    }

    /// PATCH request with retry
    pub async fn patch<T: DeserializeOwned, B: Serialize>(
        &self,
        path: &str,
        body: &B,
    ) -> Result<T, AppError> {
        let url = self.build_url(path);
        self.execute_with_retry(|| self.client.patch(&url).json(body))
            .await
    }

    /// DELETE request with retry
    pub async fn delete<T: DeserializeOwned>(&self, path: &str) -> Result<T, AppError> {
        let url = self.build_url(path);
        self.execute_with_retry(|| self.client.delete(&url)).await
    }

    /// Execute request with retry logic
    async fn execute_with_retry<F, Fut, T>(&self, request_fn: F) -> Result<T, AppError>
    where
        F: Fn() -> RequestBuilder,
        Fut: std::future::Future<Output = Result<Response, reqwest::Error>>,
        T: DeserializeOwned,
    {
        let mut last_error = None;

        for attempt in 0..=self.max_retries {
            let request = request_fn();
            let response = request.send().await;

            match response {
                Ok(resp) => {
                    let status = resp.status();

                    if status.is_success() {
                        return resp.json().await.map_err(|e| AppError::from(e));
                    }

                    // Check if we should retry
                    if Self::should_retry_status(status) && attempt < self.max_retries {
                        let body = resp.text().await.unwrap_or_default();
                        warn!(
                            "Request failed (attempt {}): {} - {}",
                            attempt + 1,
                            status,
                            body
                        );
                        last_error = Some(AppError::Network(NetworkError::Http {
                            status: status.as_u16(),
                            message: body,
                        }));

                        let delay = self.retry_base_delay * (2_u32.pow(attempt));
                        tokio::time::sleep(delay).await;
                        continue;
                    }

                    // Don't retry or max retries reached
                    let body = resp.text().await.unwrap_or_default();
                    return Err(AppError::Network(NetworkError::Http {
                        status: status.as_u16(),
                        message: body,
                    }));
                }
                Err(e) => {
                    last_error = Some(AppError::from(e));

                    if attempt < self.max_retries {
                        warn!("Request error (attempt {}): {}", attempt + 1, e);
                        let delay = self.retry_base_delay * (2_u32.pow(attempt));
                        tokio::time::sleep(delay).await;
                        continue;
                    }
                }
            }
        }

        Err(last_error.unwrap_or_else(|| {
            AppError::Network(NetworkError::Http {
                status: 0,
                message: "Max retries exceeded".to_string(),
            })
        }))
    }

    fn should_retry_status(status: reqwest::StatusCode) -> bool {
        matches!(status.as_u16(), 408 | 429 | 500 | 502 | 503 | 504)
    }

    fn build_url(&self, path: &str) -> String {
        if self.base_url.is_empty() {
            path.to_string()
        } else {
            format!(
                "{}/{}",
                self.base_url.trim_end_matches('/'),
                path.trim_start_matches('/')
            )
        }
    }
}
