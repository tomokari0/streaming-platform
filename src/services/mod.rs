//! Services module - API client, caching, image loading

pub mod api_client;
pub mod cache;
pub mod image_loader;

use crate::core::config::AppConfig;
use crate::core::{AppResult, AppState};

/// Services container
pub struct Services {
    pub api: api_client::ApiClient,
    pub cache: cache::Cache,
    pub images: image_loader::ImageLoader,
}

impl Services {
    pub fn new(config: &AppConfig) -> AppResult<Self> {
        let api = api_client::ApiClient::new(config)?;
        let cache = cache::Cache::new(config)?;
        let images = image_loader::ImageLoader::new(config)?;

        Ok(Self { api, cache, images })
    }
}
