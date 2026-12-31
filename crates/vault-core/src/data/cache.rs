//! # Block Cache
//!
//! Local filesystem cache for Solana block data to avoid repeated RPC calls.
//!
//! TTL is measured from insertion, not the blockchain timestamp. Legacy files
//! without insertion metadata are treated as expired and removed on read or cleanup.

use super::types::{CachedBlock, DataError};
use serde::{Deserialize, Serialize};
use std::collections::HashMap;
use std::fs;
use std::path::{Path, PathBuf};
use std::time::{SystemTime, UNIX_EPOCH};

/// Cache-private metadata; the original block fields remain unchanged on disk.
#[derive(Clone, Serialize, Deserialize)]
struct CacheEntry {
    #[serde(flatten)]
    block: CachedBlock,
    #[serde(default)]
    cached_at: Option<u64>,
}

impl CacheEntry {
    fn is_valid(&self, now: u64, ttl: u64) -> bool {
        self.cached_at
            .and_then(|cached_at| now.checked_sub(cached_at))
            .is_some_and(|age| age < ttl)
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
        self.get_at(slot, Self::current_timestamp())
    }

    fn get_at(&mut self, slot: u64, now: u64) -> Option<CachedBlock> {
        // Check memory cache first
        if let Some(entry) = self.memory_cache.get(&slot) {
            if entry.is_valid(now, self.cache_ttl) {
                log::debug!("Block {} found in memory cache", slot);
                return Some(entry.block.clone());
            } else {
                // Remove expired entry
                self.memory_cache.remove(&slot);
            }
        }

        // Check disk cache
        if let Ok(entry) = self.load_from_disk(slot) {
            if entry.is_valid(now, self.cache_ttl) {
                log::debug!("Block {} found in disk cache", slot);
                // Preserve insertion time when loading from disk.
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
    pub fn put(&mut self, cached_block: CachedBlock) -> Result<(), DataError> {
        self.put_at(cached_block, Self::current_timestamp())
    }

    fn put_at(&mut self, cached_block: CachedBlock, now: u64) -> Result<(), DataError> {
        let slot = cached_block.slot;
        let entry = CacheEntry {
            block: cached_block,
            cached_at: Some(now),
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
        self.contains_at(slot, Self::current_timestamp())
    }

    fn contains_at(&self, slot: u64, now: u64) -> bool {
        // Check memory first
        if let Some(entry) = self.memory_cache.get(&slot) {
            return entry.is_valid(now, self.cache_ttl);
        }

        // Check disk
        if let Ok(entry) = self.load_from_disk(slot) {
            return entry.is_valid(now, self.cache_ttl);
        }

        false
    }

    /// Clear expired entries from cache
    pub fn cleanup(&mut self) -> Result<(), DataError> {
        self.cleanup_at(Self::current_timestamp())
    }

    fn cleanup_at(&mut self, now: u64) -> Result<(), DataError> {
        // Clean memory cache
        let cache_ttl = self.cache_ttl;
        self.memory_cache.retain(|_, entry| entry.is_valid(now, cache_ttl));

        // Clean disk cache
        let entries = fs::read_dir(&self.cache_dir)
            .map_err(|e| DataError::Cache(format!("Failed to read cache dir: {}", e)))?;

        for entry in entries {
            let entry = entry
                .map_err(|e| DataError::Cache(format!("Failed to read dir entry: {}", e)))?;

            if let Some(file_name) = entry.file_name().to_str() {
                if let Some(slot_str) = file_name.strip_suffix(".json") {
                    if let Ok(slot) = slot_str.parse::<u64>() {
                        if let Ok(cached_entry) = self.load_from_disk(slot) {
                            if !cached_entry.is_valid(now, self.cache_ttl) {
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

    fn current_timestamp() -> u64 {
        SystemTime::now()
            .duration_since(UNIX_EPOCH)
            .unwrap_or_default()
            .as_secs()
    }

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
            return Err(DataError::Cache(format!("Cache file not found for slot {}", slot)));
        }

        let json_data = fs::read_to_string(file_path)?;
        let entry: CacheEntry = serde_json::from_str(&json_data)?;
        Ok(entry)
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

        // Remove oldest entries by insertion time if adding would exceed capacity.
        if !self.memory_cache.contains_key(&slot)
            && self.memory_cache.len() >= self.max_memory_entries
        {
            let oldest_slot = self.memory_cache
                .iter()
                .min_by_key(|(slot, entry)| (entry.cached_at, **slot))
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

#[cfg(test)]
mod tests {
    use super::*;
    use tempfile::tempdir;

    fn block(slot: u64, block_time: i64) -> CachedBlock {
        CachedBlock {
            slot,
            raw_data: vec![0, 1, 2, 255],
            transaction_count: 1,
            block_time: Some(block_time),
            block_hash: "test-block".to_string(),
            parent_slot: slot - 1,
        }
    }

    #[test]
    fn test_historical_block_public_api() {
        let dir = tempdir().unwrap();
        let mut cache = BlockCache::new(dir.path()).unwrap();
        cache.set_ttl(60);
        let original = block(42, 1);
        cache.put(original.clone()).unwrap();
        assert!(cache.contains(42));
        let loaded = cache.get(42).unwrap();
        assert_eq!(loaded.block_time, original.block_time);
        assert_eq!(loaded.raw_data, original.raw_data);
    }

    #[test]
    fn test_insertion_age_is_preserved_across_reads_and_reopening() {
        let dir = tempdir().unwrap();
        let original = block(42, 1);
        let mut cache = BlockCache::new(dir.path()).unwrap();
        cache.set_ttl(10);
        cache.put_at(original.clone(), 100).unwrap();
        assert!(cache.contains_at(42, 109));
        assert_eq!(cache.get_at(42, 109).unwrap().raw_data, original.raw_data);
        drop(cache);

        let mut reopened = BlockCache::new(dir.path()).unwrap();
        reopened.set_ttl(10);
        assert!(reopened.contains_at(42, 109));
        let loaded = reopened.get_at(42, 109).unwrap();
        assert_eq!(loaded.block_time, original.block_time);
        assert_eq!(loaded.raw_data, original.raw_data);
        assert_eq!(reopened.memory_cache.get(&42).unwrap().cached_at, Some(100));
        assert!(!reopened.contains_at(42, 110));
        assert!(reopened.get_at(42, 110).is_none());
        assert!(!reopened.cache_file_path(42).exists());
    }

    #[test]
    fn test_cleanup_uses_insertion_age_for_memory_and_disk() {
        let dir = tempdir().unwrap();
        let mut cache = BlockCache::new(dir.path()).unwrap();
        cache.set_ttl(10);
        cache.put_at(block(41, 1), 100).unwrap();
        cache.put_at(block(42, 2), 105).unwrap();
        cache.put_at(block(43, 3), 100).unwrap();
        cache.memory_cache.remove(&43); // Exercise an expired disk-only entry.
        cache.cleanup_at(110).unwrap();
        assert!(!cache.memory_cache.contains_key(&41));
        assert!(!cache.cache_file_path(41).exists());
        assert!(!cache.cache_file_path(43).exists());
        assert!(cache.contains_at(42, 110));
        assert!(cache.cache_file_path(42).exists());
    }

    #[test]
    fn test_zero_ttl_and_future_timestamps() {
        let dir = tempdir().unwrap();
        let mut cache = BlockCache::new(dir.path()).unwrap();
        cache.set_ttl(10);
        // A future blockchain timestamp does not affect insertion age.
        cache.put_at(block(42, i64::MAX), 100).unwrap();
        assert!(cache.contains_at(42, 100));
        assert_eq!(cache.get_at(42, 100).unwrap().block_time, Some(i64::MAX));
        // If the clock moves backwards, an entry apparently from the future is stale.
        assert!(!cache.contains_at(42, 99));
        assert!(cache.get_at(42, 99).is_none());
        cache.put_at(block(43, 1), 100).unwrap();
        cache.set_ttl(0);
        assert!(!cache.contains_at(43, 100));
        cache.cleanup_at(100).unwrap();
        assert!(cache.get_at(43, 100).is_none());
        assert!(!cache.cache_file_path(43).exists());
    }

    #[test]
    fn test_legacy_files_are_stale() {
        let dir = tempdir().unwrap();
        let mut cache = BlockCache::new(dir.path()).unwrap();
        for slot in [42, 43] {
            let legacy_block = block(slot, 100);
            fs::write(
                cache.cache_file_path(slot),
                serde_json::to_vec(&legacy_block).unwrap(),
            ).unwrap();
        }
        assert!(!cache.contains_at(42, 100));
        assert!(cache.get_at(42, 100).is_none());
        assert!(!cache.cache_file_path(42).exists());
        cache.cleanup_at(100).unwrap();
        assert!(!cache.cache_file_path(43).exists());
    }

    #[test]
    fn test_memory_eviction_orders_by_insertion_age() {
        let dir = tempdir().unwrap();
        let mut cache = BlockCache::new(dir.path()).unwrap();
        cache.max_memory_entries = 2;
        cache.put_at(block(41, 1000), 100).unwrap();
        cache.put_at(block(42, 1), 101).unwrap();
        cache.put_at(block(43, 2), 102).unwrap();
        assert!(!cache.memory_cache.contains_key(&41));
        assert!(cache.memory_cache.contains_key(&42));
        assert!(cache.memory_cache.contains_key(&43));
        assert!(cache.cache_file_path(41).exists());
    }
}
