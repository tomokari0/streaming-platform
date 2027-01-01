//! Image loading with caching and progressive loading

use crate::core::config::AppConfig;
use crate::core::errors::AppError;
use crate::services::cache::ImageCache;
use reqwest::Client;
use std::sync::Arc;
use tokio::sync::Semaphore;
use tracing::{debug, warn};

/// Image loader with caching and concurrency control
pub struct ImageLoader {
    client: Client,
    cache: Arc<ImageCache>,
    semaphore: Arc<Semaphore>,
    placeholder_color: String,
}

impl ImageLoader {
    pub fn new(config: &AppConfig) -> Result<Self, AppError> {
        let client = Client::builder()
            .timeout(std::time::Duration::from_secs(15))
            .build()
            .map_err(|e| AppError::from(e))?;

        let cache = Arc::new(ImageCache::new(config)?);
        let semaphore = Arc::new(Semaphore::new(10)); // Max 10 concurrent downloads

        Ok(Self {
            client,
            cache,
            semaphore,
            placeholder_color: config.ui.placeholder_color.clone(),
        })
    }

    /// Load image from URL with caching
    pub async fn load(&self, url: &str) -> Result<Vec<u8>, AppError> {
        // Check cache first
        if let Some(data) = self.cache.get(url).await {
            debug!("Image cache hit: {}", url);
            return Ok(data);
        }

        // Download with concurrency control
        let _permit = self
            .semaphore
            .acquire()
            .await
            .map_err(|e| AppError::from(e))?;

        debug!("Downloading image: {}", url);
        let response = self.client.get(url).send().await?;

        if !response.status().is_success() {
            warn!("Failed to download image: {} - {}", url, response.status());
            return Err(AppError::from(response.error_for_status().unwrap_err()));
        }

        let data = response.bytes().await?.to_vec();

        // Cache the image
        self.cache.set(url, data.clone()).await;

        Ok(data)
    }

    /// Load image with fallback placeholder
    pub async fn load_or_placeholder(&self, url: &str) -> Vec<u8> {
        self.load(url)
            .await
            .unwrap_or_else(|_| self.placeholder_bytes())
    }

    /// Preload images in background
    pub async fn preload(&self, urls: Vec<String>) {
        for url in urls {
            let cache = self.cache.clone();
            let client = self.client.clone();
            let semaphore = self.semaphore.clone();

            tokio::spawn(async move {
                let _permit = semaphore.acquire().await.ok();

                if cache.get(&url).await.is_some() {
                    return;
                }

                if let Ok(response) = client.get(&url).send().await {
                    if response.status().is_success() {
                        if let Ok(data) = response.bytes().await {
                            cache.set(&url, data.to_vec()).await;
                        }
                    }
                }
            });
        }
    }

    /// Get placeholder color as bytes (1x1 pixel)
    fn placeholder_bytes(&self) -> Vec<u8> {
        // Return a minimal PNG placeholder
        // This is a 1x1 transparent PNG
        vec![
            0x89, 0x50, 0x4E, 0x47, 0x0D, 0x0A, 0x1A, 0x0A, 0x00, 0x00, 0x00, 0x0D, 0x49, 0x48,
            0x44, 0x52, 0x00, 0x00, 0x00, 0x01, 0x00, 0x00, 0x00, 0x01, 0x08, 0x06, 0x00, 0x00,
            0x00, 0x1F, 0x15, 0xC4, 0x89, 0x00, 0x00, 0x00, 0x0A, 0x49, 0x44, 0x41, 0x54, 0x08,
            0xD7, 0x63, 0xF8, 0xFF, 0xFF, 0x3F, 0x00, 0x05, 0xFE, 0x02, 0xFE, 0xA7, 0x5A, 0x00,
            0x00, 0x00, 0x00, 0x49, 0x45, 0x4E, 0x44, 0xAE, 0x42, 0x60, 0x82,
        ]
    }

    /// Get placeholder color
    pub fn placeholder_color(&self) -> &str {
        &self.placeholder_color
    }

    /// Clear image cache
    pub async fn clear_cache(&self) {
        // Would need to implement cache clearing
    }
}
