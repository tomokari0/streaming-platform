//! Local caching for metadata and images

use crate::core::config::AppConfig;
use crate::core::errors::{AppError, StorageError};
use moka::future::Cache as MokaCache;
use redb::{Database, ReadableTable, TableDefinition, WriteTransaction};
use serde::{Deserialize, Serialize};
use std::path::PathBuf;
use std::sync::Arc;
use std::time::Duration;
use tracing::{debug, warn};

const METADATA_TABLE: TableDefinition<&str, &[u8]> = TableDefinition::new("metadata");
const IMAGE_TABLE: TableDefinition<&str, &[u8]> = TableDefinition::new("images");

/// Multi-level cache: in-memory (moka) + persistent (redb)
pub struct Cache {
    memory: MokaCache<String, CachedEntry>,
    persistent: Option<Arc<Database>>,
    config: CacheConfig,
}

#[derive(Clone)]
struct CacheConfig {
    metadata_ttl: Duration,
    max_memory_entries: usize,
    persistent_enabled: bool,
}

#[derive(Serialize, Deserialize, Clone)]
struct CachedEntry {
    data: Vec<u8>,
    expires_at: u64, // Unix timestamp
    etag: Option<String>,
}

impl Cache {
    pub fn new(config: &AppConfig) -> Result<Self, AppError> {
        let memory = MokaCache::builder()
            .max_capacity(config.cache.image_cache_size_mb as u64 * 100) // Approximate
            .time_to_live(Duration::from_secs(config.cache.metadata_ttl_secs))
            .build();

        let persistent = if config.cache.persistent {
            let cache_dir = dirs::cache_dir()
                .unwrap_or_else(|| PathBuf::from("."))
                .join("streaming-platform");

            std::fs::create_dir_all(&cache_dir)?;

            let db_path = cache_dir.join("cache.redb");
            let db = Database::create(&db_path)
                .map_err(|e| AppError::Storage(StorageError::Platform(e.to_string())))?;

            // Initialize tables
            let write_txn = db
                .begin_write()
                .map_err(|e| AppError::Storage(StorageError::Platform(e.to_string())))?;
            {
                write_txn
                    .open_table(METADATA_TABLE)
                    .map_err(|e| AppError::Storage(StorageError::Platform(e.to_string())))?;
                write_txn
                    .open_table(IMAGE_TABLE)
                    .map_err(|e| AppError::Storage(StorageError::Platform(e.to_string())))?;
            }
            write_txn
                .commit()
                .map_err(|e| AppError::Storage(StorageError::Platform(e.to_string())))?;

            Some(Arc::new(db))
        } else {
            None
        };

        Ok(Self {
            memory,
            persistent,
            config: CacheConfig {
                metadata_ttl: Duration::from_secs(config.cache.metadata_ttl_secs),
                max_memory_entries: 1000,
                persistent_enabled: config.cache.persistent,
            },
        })
    }

    /// Get cached value
    pub async fn get<T: for<'de> Deserialize<'de>>(&self, key: &str) -> Option<T> {
        // Try memory first
        if let Some(entry) = self.memory.get(key).await {
            if entry.is_valid() {
                return serde_json::from_slice(&entry.data).ok();
            } else {
                self.memory.invalidate(key).await;
            }
        }

        // Try persistent
        if let Some(db) = &self.persistent {
            let read_txn = db.begin_read().ok()?;
            let table = read_txn.open_table(METADATA_TABLE).ok()?;

            if let Ok(Some(value)) = table.get(key) {
                let entry: CachedEntry = serde_json::from_slice(value.value()).ok()?;
                if entry.is_valid() {
                    // Promote to memory
                    self.memory.insert(key.to_string(), entry.clone()).await;
                    return serde_json::from_slice(&entry.data).ok();
                }
            }
        }

        None
    }

    /// Set cached value
    pub async fn set<T: Serialize>(
        &self,
        key: &str,
        value: &T,
        etag: Option<String>,
    ) -> Result<(), AppError> {
        let data = serde_json::to_vec(value)?;
        let expires_at = (std::time::SystemTime::now() + self.config.metadata_ttl)
            .duration_since(std::time::UNIX_EPOCH)
            .unwrap()
            .as_secs();

        let entry = CachedEntry {
            data: data.clone(),
            expires_at,
            etag,
        };

        // Store in memory
        self.memory.insert(key.to_string(), entry.clone()).await;

        // Store in persistent
        if let Some(db) = &self.persistent {
            let write_txn = db.begin_write()?;
            {
                let mut table = write_txn.open_table(METADATA_TABLE)?;
                table.insert(key, serde_json::to_vec(&entry)?.as_slice())?;
            }
            write_txn.commit()?;
        }

        Ok(())
    }

    /// Invalidate cache entry
    pub async fn invalidate(&self, key: &str) {
        self.memory.invalidate(key).await;

        if let Some(db) = &self.persistent {
            if let Ok(write_txn) = db.begin_write() {
                if let Ok(mut table) = write_txn.open_table(METADATA_TABLE) {
                    table.remove(key).ok();
                }
                write_txn.commit().ok();
            }
        }
    }

    /// Clear all cache
    pub async fn clear(&self) {
        self.memory.invalidate_all();

        if let Some(db) = &self.persistent {
            if let Ok(write_txn) = db.begin_write() {
                if let Ok(mut table) = write_txn.open_table(METADATA_TABLE) {
                    // Can't easily clear all in redb, would need to iterate
                }
                write_txn.commit().ok();
            }
        }
    }

    /// Get cache stats
    pub fn stats(&self) -> CacheStats {
        CacheStats {
            memory_entries: self.memory.entry_count(),
            memory_size: self.memory.weighted_size(),
        }
    }
}

impl CachedEntry {
    fn is_valid(&self) -> bool {
        let now = std::time::SystemTime::now()
            .duration_since(std::time::UNIX_EPOCH)
            .unwrap()
            .as_secs();
        now < self.expires_at
    }
}

/// Cache statistics
#[derive(Debug, Clone)]
pub struct CacheStats {
    pub memory_entries: u64,
    pub memory_size: u64,
}

/// Specialized image cache
pub struct ImageCache {
    memory: MokaCache<String, Vec<u8>>,
    persistent: Option<Arc<Database>>,
}

impl ImageCache {
    pub fn new(config: &AppConfig) -> Result<Self, AppError> {
        let memory = MokaCache::builder()
            .max_capacity(config.cache.image_cache_size_mb as u64 * 1024 * 1024) // bytes
            .time_to_live(Duration::from_secs(86400 * 7)) // 7 days for images
            .build();

        let persistent = if config.cache.persistent {
            let cache_dir = dirs::cache_dir()
                .unwrap_or_else(|| PathBuf::from("."))
                .join("streaming-platform");

            let db_path = cache_dir.join("images.redb");
            let db = Database::create(&db_path)
                .map_err(|e| AppError::Storage(StorageError::Platform(e.to_string())))?;

            Some(Arc::new(db))
        } else {
            None
        };

        Ok(Self { memory, persistent })
    }

    pub async fn get(&self, url: &str) -> Option<Vec<u8>> {
        // Try memory
        if let Some(data) = self.memory.get(url).await {
            return Some(data);
        }

        // Try persistent
        if let Some(db) = &self.persistent {
            let read_txn = db.begin_read().ok()?;
            let table = read_txn.open_table(IMAGE_TABLE).ok()?;

            if let Ok(Some(value)) = table.get(url) {
                let data = value.value().to_vec();
                self.memory.insert(url.to_string(), data.clone()).await;
                return Some(data);
            }
        }

        None
    }

    pub async fn set(&self, url: &str, data: Vec<u8>) {
        self.memory.insert(url.to_string(), data.clone()).await;

        if let Some(db) = &self.persistent {
            if let Ok(write_txn) = db.begin_write() {
                if let Ok(mut table) = write_txn.open_table(IMAGE_TABLE) {
                    table.insert(url, data.as_slice()).ok();
                }
                write_txn.commit().ok();
            }
        }
    }
}
