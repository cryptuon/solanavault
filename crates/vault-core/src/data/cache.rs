//! # Block Cache
//!
//! Local filesystem cache for Solana block data to avoid repeated RPC calls.

use super::types::{CachedBlock, DataError};
use std::collections::HashMap;
use std::fs;
use std::path::{Path, PathBuf};
use std::time::SystemTime;

// Historical blocks can be much older than the cache TTL.
#[derive(serde::Serialize, serde::Deserialize)]
struct CacheEntry {
    cached_at: SystemTime,
    #[serde(flatten)]
    block: CachedBlock,
}

impl CacheEntry {
    fn is_valid(&self, ttl: u64) -> bool {
        self.cached_at.elapsed().unwrap_or_default().as_secs() < ttl
    }
}

/// Local filesystem cache for block data
pub struct BlockCache {
    cache_dir: PathBuf,
    cache_ttl: u64, // Time-to-live in seconds
    memory_cache: HashMap<u64, CacheEntry>,
    max_memory_entries: usize,
}

impl BlockCache {
    /// Create a new block cache
    pub fn new<P: AsRef<Path>>(cache_dir: P) -> Result<Self, DataError> {
        let cache_dir = cache_dir.as_ref().to_path_buf();

        // Create cache directory if it doesn't exist
        if !cache_dir.exists() {
            fs::create_dir_all(&cache_dir)
                .map_err(|e| DataError::Cache(format!("Failed to create cache dir: {}", e)))?;
        }

        Ok(Self {
            cache_dir,
            cache_ttl: 24 * 60 * 60, // 24 hours default TTL
            memory_cache: HashMap::new(),
            max_memory_entries: 100, // Keep last 100 blocks in memory
        })
    }

    /// Get a block from cache (memory first, then disk)
    pub fn get(&mut self, slot: u64) -> Option<CachedBlock> {
        // Check memory cache first
        if let Some(entry) = self.memory_cache.get(&slot) {
            if entry.is_valid(self.cache_ttl) {
                log::debug!("Block {} found in memory cache", slot);
                return Some(entry.block.clone());
            } else {
                // Remove expired entry
                self.memory_cache.remove(&slot);
            }
        }

        // Check disk cache
        if let Ok(entry) = self.load_from_disk(slot) {
            if entry.is_valid(self.cache_ttl) {
                log::debug!("Block {} found in disk cache", slot);
                // Add to memory cache
                let block = entry.block.clone();
                self.add_to_memory_cache(entry);
                return Some(block);
            } else {
                // Remove expired file
                let _ = self.remove_from_disk(slot);
            }
        }

        None
    }

    /// Store a block in cache (both memory and disk)
    pub fn put(&mut self, block: CachedBlock) -> Result<(), DataError> {
        let slot = block.slot;

        let entry = CacheEntry {
            cached_at: SystemTime::now(),
            block,
        };

        // Save to disk
        self.save_to_disk(&entry)?;

        // Add to memory cache
        self.add_to_memory_cache(entry);

        log::debug!("Cached block {} to memory and disk", slot);
        Ok(())
    }

    /// Check if a block is cached and valid
    pub fn contains(&self, slot: u64) -> bool {
        // Check memory first
        if let Some(entry) = self.memory_cache.get(&slot) {
            return entry.is_valid(self.cache_ttl);
        }

        // Check disk
        if let Ok(entry) = self.load_from_disk(slot) {
            return entry.is_valid(self.cache_ttl);
        }

        false
    }

    /// Clear expired entries from cache
    pub fn cleanup(&mut self) -> Result<(), DataError> {
        let cache_ttl = self.cache_ttl;
        self.memory_cache
            .retain(|_, entry| entry.is_valid(cache_ttl));

        // Clean disk cache
        let entries = fs::read_dir(&self.cache_dir)
            .map_err(|e| DataError::Cache(format!("Failed to read cache dir: {}", e)))?;

        for entry in entries {
            let entry =
                entry.map_err(|e| DataError::Cache(format!("Failed to read dir entry: {}", e)))?;

            if let Some(file_name) = entry.file_name().to_str() {
                if let Some(slot_str) = file_name.strip_suffix(".json") {
                    if let Ok(slot) = slot_str.parse::<u64>() {
                        if let Ok(cached) = self.load_from_disk(slot) {
                            if !cached.is_valid(self.cache_ttl) {
                                let _ = fs::remove_file(entry.path());
                                log::debug!("Removed expired cache file for slot {}", slot);
                            }
                        }
                    }
                }
            }
        }

        Ok(())
    }

    /// Get cache statistics
    pub fn stats(&self) -> CacheStats {
        let disk_entries = self.count_disk_entries();
        let memory_size = self.memory_cache.len();

        CacheStats {
            memory_entries: memory_size,
            disk_entries,
            cache_dir: self.cache_dir.clone(),
            ttl_seconds: self.cache_ttl,
        }
    }

    /// Set cache TTL
    pub fn set_ttl(&mut self, ttl_seconds: u64) {
        self.cache_ttl = ttl_seconds;
    }

    // Private helper methods

    fn cache_file_path(&self, slot: u64) -> PathBuf {
        self.cache_dir.join(format!("{}.json", slot))
    }

    fn save_to_disk(&self, entry: &CacheEntry) -> Result<(), DataError> {
        let file_path = self.cache_file_path(entry.block.slot);
        let json_data = serde_json::to_string_pretty(entry)?;
        fs::write(file_path, json_data)?;
        Ok(())
    }

    fn load_from_disk(&self, slot: u64) -> Result<CacheEntry, DataError> {
        let file_path = self.cache_file_path(slot);
        if !file_path.exists() {
            return Err(DataError::Cache(format!(
                "Cache file not found for slot {}",
                slot
            )));
        }

        let json_data = fs::read_to_string(file_path)?;
        Ok(serde_json::from_str(&json_data)?)
    }

    fn remove_from_disk(&self, slot: u64) -> Result<(), DataError> {
        let file_path = self.cache_file_path(slot);
        if file_path.exists() {
            fs::remove_file(file_path)?;
        }
        Ok(())
    }

    fn add_to_memory_cache(&mut self, entry: CacheEntry) {
        let slot = entry.block.slot;

        // Remove oldest entries if cache is full
        if self.memory_cache.len() >= self.max_memory_entries {
            let oldest_slot = self
                .memory_cache
                .iter()
                .min_by_key(|(_, block)| block.cached_at)
                .map(|(slot, _)| *slot);

            if let Some(oldest_slot) = oldest_slot {
                self.memory_cache.remove(&oldest_slot);
            }
        }

        self.memory_cache.insert(slot, entry);
    }

    fn count_disk_entries(&self) -> usize {
        fs::read_dir(&self.cache_dir)
            .map(|entries| {
                entries
                    .filter_map(|entry| {
                        entry.ok().and_then(|e| {
                            e.file_name()
                                .to_str()
                                .and_then(|name| name.strip_suffix(".json"))
                                .and_then(|slot_str| slot_str.parse::<u64>().ok())
                        })
                    })
                    .count()
            })
            .unwrap_or(0)
    }
}

/// Cache statistics
#[derive(Debug)]
pub struct CacheStats {
    pub memory_entries: usize,
    pub disk_entries: usize,
    pub cache_dir: PathBuf,
    pub ttl_seconds: u64,
}
