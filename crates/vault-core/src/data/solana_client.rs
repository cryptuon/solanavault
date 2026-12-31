//! # Real Solana Block Data Client
//!
//! Fetches real block data from Solana mainnet/devnet for compression testing.

use crate::data::CachedBlock;
use serde::{Deserialize, Serialize};
use solana_client::client_error::{ClientError, ClientErrorKind};
use solana_client::nonblocking::rpc_client::RpcClient;
use solana_client::rpc_request::RpcError;
use solana_sdk::clock::Slot;
use solana_sdk::commitment_config::CommitmentConfig;
use solana_transaction_status::UiTransactionEncoding;
use std::collections::HashMap;
use thiserror::Error;

/// Error types for Solana data fetching
#[derive(Error, Debug)]
pub enum SolanaDataError {
    #[error("RPC client error: {0}")]
    RpcError(#[from] solana_client::client_error::ClientError),

    #[error("Block not found: slot {0}")]
    BlockNotFound(Slot),

    #[error("Serialization error: {0}")]
    SerializationError(#[from] serde_json::Error),

    #[error("IO error: {0}")]
    IoError(#[from] std::io::Error),
}

pub(super) fn classify_rpc_error(slot: Slot, error: ClientError) -> SolanaDataError {
    use solana_client::rpc_custom_error::{
        JSON_RPC_SERVER_ERROR_BLOCK_NOT_AVAILABLE,
        JSON_RPC_SERVER_ERROR_LONG_TERM_STORAGE_SLOT_SKIPPED, JSON_RPC_SERVER_ERROR_SLOT_SKIPPED,
    };

    match error.kind() {
        ClientErrorKind::RpcError(RpcError::RpcResponseError {
            code:
                JSON_RPC_SERVER_ERROR_BLOCK_NOT_AVAILABLE
                | JSON_RPC_SERVER_ERROR_SLOT_SKIPPED
                | JSON_RPC_SERVER_ERROR_LONG_TERM_STORAGE_SLOT_SKIPPED,
            ..
        }) => SolanaDataError::BlockNotFound(slot),
        _ => SolanaDataError::RpcError(error),
    }
}

/// Configuration for Solana data fetching
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct SolanaClientConfig {
    /// RPC endpoint URL
    pub rpc_url: String,

    /// Maximum number of blocks to fetch in one request
    pub max_blocks_per_request: usize,

    /// Whether to include transaction details
    pub include_transactions: bool,

    /// Transaction encoding format
    pub transaction_encoding: UiTransactionEncoding,

    /// Whether to include rewards
    pub include_rewards: bool,

    /// Cache directory for storing fetched blocks
    pub cache_dir: Option<String>,
}

impl Default for SolanaClientConfig {
    fn default() -> Self {
        Self {
            rpc_url: "https://api.mainnet-beta.solana.com".to_string(),
            max_blocks_per_request: 100,
            include_transactions: true,
            transaction_encoding: UiTransactionEncoding::Base64,
            include_rewards: false,
            cache_dir: Some("./solana_block_cache".to_string()),
        }
    }
}

/// Real Solana block data fetcher
pub struct SolanaBlockDataClient {
    /// RPC client for connecting to Solana
    rpc_client: RpcClient,

    /// Configuration
    pub config: SolanaClientConfig,

    /// Local cache of fetched blocks
    block_cache: HashMap<Slot, CachedBlock>,

    /// Statistics
    stats: SolanaClientStats,
}

/// Statistics for the Solana client
#[derive(Debug, Clone, Default, Serialize, Deserialize)]
pub struct SolanaClientStats {
    pub blocks_fetched: usize,
    pub cache_hits: usize,
    pub rpc_requests: usize,
    pub total_bytes_fetched: usize,
    pub average_block_size: f64,
    pub fetch_errors: usize,
}

impl SolanaBlockDataClient {
    /// Creates a new Solana block data client
    pub fn new() -> Self {
        let config = SolanaClientConfig::default();
        Self::with_config(config)
    }

    /// Creates a new client with custom configuration
    pub fn with_config(config: SolanaClientConfig) -> Self {
        let rpc_client = RpcClient::new(config.rpc_url.clone());

        Self {
            rpc_client,
            config,
            block_cache: HashMap::new(),
            stats: SolanaClientStats::default(),
        }
    }

    /// Creates a client for devnet testing
    pub fn devnet() -> Self {
        let mut config = SolanaClientConfig::default();
        config.rpc_url = "https://api.devnet.solana.com".to_string();
        Self::with_config(config)
    }

    /// Fetches a single block by slot number
    pub async fn fetch_block(&mut self, slot: Slot) -> Result<CachedBlock, SolanaDataError> {
        // Check cache first
        if let Some(cached_block) = self.block_cache.get(&slot) {
            self.stats.cache_hits += 1;
            return Ok(cached_block.clone());
        }

        println!("📡 Fetching block {} from Solana RPC...", slot);

        // Fetch from RPC
        self.stats.rpc_requests += 1;

        let block_result = self
            .rpc_client
            .get_block_with_config(
                slot,
                solana_client::rpc_config::RpcBlockConfig {
                    encoding: Some(self.config.transaction_encoding),
                    transaction_details: Some(solana_transaction_status::TransactionDetails::Full),
                    rewards: Some(self.config.include_rewards),
                    commitment: Some(CommitmentConfig::confirmed()),
                    max_supported_transaction_version: Some(1),
                },
            )
            .await;

        let block = match block_result {
            Ok(block) => block,
            Err(e) => {
                self.stats.fetch_errors += 1;
                return Err(classify_rpc_error(slot, e));
            }
        };

        // Convert to our cached block format
        let cached_block = CachedBlock::from_rpc(slot, block)?;

        // Update statistics
        self.stats.blocks_fetched += 1;
        self.stats.total_bytes_fetched += cached_block.raw_data.len();
        self.stats.average_block_size =
            self.stats.total_bytes_fetched as f64 / self.stats.blocks_fetched as f64;

        // Cache the block
        self.block_cache.insert(slot, cached_block.clone());

        // Save to disk cache if configured
        if let Some(ref cache_dir) = self.config.cache_dir {
            self.save_block_to_cache(cache_dir, slot, &cached_block)
                .await?;
        }

        println!(
            "✅ Fetched block {} ({} bytes, {} transactions)",
            slot,
            cached_block.raw_data.len(),
            cached_block.transaction_count
        );

        Ok(cached_block)
    }

    /// Fetches multiple blocks by slot range
    pub async fn fetch_block_range(
        &mut self,
        start_slot: Slot,
        end_slot: Slot,
    ) -> Result<Vec<CachedBlock>, SolanaDataError> {
        println!(
            "📡 Fetching block range {} to {} from Solana...",
            start_slot, end_slot
        );

        let mut blocks = Vec::new();

        if start_slot > end_slot {
            return Ok(blocks);
        }
        self.stats.rpc_requests += 1;
        let slots = self
            .rpc_client
            .get_blocks_with_commitment(start_slot, Some(end_slot), CommitmentConfig::confirmed())
            .await?;

        for slot in slots {
            match self.fetch_block(slot).await {
                Ok(block) => blocks.push(block),
                Err(SolanaDataError::BlockNotFound(_)) => {
                    println!("⚠️  Block {} not found, skipping", slot);
                    continue;
                }
                Err(e) => {
                    println!("❌ Error fetching block {}: {}", slot, e);
                    return Err(e);
                }
            }

            // Rate limiting - small delay between requests
            tokio::time::sleep(tokio::time::Duration::from_millis(100)).await;
        }

        println!(
            "✅ Fetched {} blocks from range {} to {}",
            blocks.len(),
            start_slot,
            end_slot
        );
        Ok(blocks)
    }

    /// Fetches recent blocks from the current slot
    pub async fn fetch_recent_blocks(
        &mut self,
        count: usize,
    ) -> Result<Vec<CachedBlock>, SolanaDataError> {
        println!("📡 Fetching {} recent blocks from Solana...", count);

        // Get current slot
        self.stats.rpc_requests += 1;
        let current_slot = self.rpc_client.get_slot().await?;

        println!("Current slot: {}", current_slot);

        // Fetch the most recent blocks
        let start_slot = current_slot.saturating_sub(count as u64);
        self.fetch_block_range(start_slot, current_slot).await
    }

    /// Fetches blocks with specific characteristics for testing
    pub async fn fetch_test_blocks(&mut self) -> Result<TestBlockSet, SolanaDataError> {
        println!("📡 Fetching diverse test blocks for compression testing...");

        let mut test_set = TestBlockSet::new();

        // Get recent blocks first
        let recent_blocks = self.fetch_recent_blocks(20).await?;

        // Categorize blocks by characteristics
        for block in recent_blocks {
            let characteristics = self.analyze_block_characteristics(&block);

            match characteristics.block_type {
                BlockType::Small => {
                    if test_set.small_blocks.len() < 3 {
                        test_set.small_blocks.push(block);
                    }
                }
                BlockType::Large => {
                    if test_set.large_blocks.len() < 3 {
                        test_set.large_blocks.push(block);
                    }
                }
                BlockType::HighVolume => {
                    if test_set.high_volume_blocks.len() < 3 {
                        test_set.high_volume_blocks.push(block);
                    }
                }
                BlockType::DeFi => {
                    if test_set.defi_blocks.len() < 3 {
                        test_set.defi_blocks.push(block);
                    }
                }
                BlockType::Mixed => {
                    if test_set.mixed_blocks.len() < 3 {
                        test_set.mixed_blocks.push(block);
                    }
                }
            }
        }

        println!("✅ Collected test block set:");
        println!("   Small blocks: {}", test_set.small_blocks.len());
        println!("   Large blocks: {}", test_set.large_blocks.len());
        println!(
            "   High volume blocks: {}",
            test_set.high_volume_blocks.len()
        );
        println!("   DeFi blocks: {}", test_set.defi_blocks.len());
        println!("   Mixed blocks: {}", test_set.mixed_blocks.len());

        Ok(test_set)
    }

    /// Analyzes block characteristics for categorization
    fn analyze_block_characteristics(&self, block: &CachedBlock) -> BlockCharacteristics {
        let size = block.raw_data.len();
        let tx_count = block.transaction_count;

        let block_type = if tx_count < 100 {
            BlockType::Small
        } else if tx_count > 1000 {
            BlockType::HighVolume
        } else if size > 100_000 {
            BlockType::Large
        } else if self.is_defi_heavy_block(block) {
            BlockType::DeFi
        } else {
            BlockType::Mixed
        };

        BlockCharacteristics {
            block_type,
            transaction_count: tx_count,
            size_bytes: size,
            estimated_defi_ratio: self.estimate_defi_ratio(block),
        }
    }

    /// Estimates if block is DeFi heavy (heuristic)
    fn is_defi_heavy_block(&self, block: &CachedBlock) -> bool {
        // Simple heuristic: look for patterns in the raw data that suggest DeFi activity
        let raw_str = String::from_utf8_lossy(&block.raw_data);

        // Look for common DeFi program patterns
        let defi_indicators = [
            "Swap",
            "swap",
            "DEX",
            "dex",
            "AMM",
            "amm",
            "liquidity",
            "pool",
            "stake",
            "yield",
        ];

        let indicator_count = defi_indicators
            .iter()
            .map(|indicator| raw_str.matches(indicator).count())
            .sum::<usize>();

        indicator_count > 10 // Arbitrary threshold
    }

    /// Estimates DeFi transaction ratio
    fn estimate_defi_ratio(&self, block: &CachedBlock) -> f64 {
        let raw_str = String::from_utf8_lossy(&block.raw_data);
        let defi_matches = raw_str.matches("swap").count() + raw_str.matches("dex").count();
        let total_tx = block.transaction_count.max(1);

        (defi_matches as f64 / total_tx as f64).min(1.0)
    }

    /// Saves block to disk cache
    async fn save_block_to_cache(
        &self,
        cache_dir: &str,
        slot: Slot,
        block: &CachedBlock,
    ) -> Result<(), SolanaDataError> {
        std::fs::create_dir_all(cache_dir)?;

        let file_path = format!("{}/block_{}.json", cache_dir, slot);
        let serialized = serde_json::to_vec_pretty(block)?;

        tokio::fs::write(file_path, serialized).await?;
        Ok(())
    }

    /// Loads block from disk cache
    pub async fn load_block_from_cache(
        &mut self,
        cache_dir: &str,
        slot: Slot,
    ) -> Result<Option<CachedBlock>, SolanaDataError> {
        let file_path = format!("{}/block_{}.json", cache_dir, slot);

        match tokio::fs::read(file_path).await {
            Ok(data) => {
                let block: CachedBlock = serde_json::from_slice(&data)?;
                self.block_cache.insert(slot, block.clone());
                Ok(Some(block))
            }
            Err(_) => Ok(None), // File doesn't exist
        }
    }

    /// Gets client statistics
    pub fn get_stats(&self) -> &SolanaClientStats {
        &self.stats
    }

    /// Gets cached blocks count
    pub fn cached_blocks_count(&self) -> usize {
        self.block_cache.len()
    }

    /// Clears the block cache
    pub fn clear_cache(&mut self) {
        self.block_cache.clear();
    }
}

/// Test block set with different characteristics
#[derive(Debug, Clone)]
pub struct TestBlockSet {
    pub small_blocks: Vec<CachedBlock>,
    pub large_blocks: Vec<CachedBlock>,
    pub high_volume_blocks: Vec<CachedBlock>,
    pub defi_blocks: Vec<CachedBlock>,
    pub mixed_blocks: Vec<CachedBlock>,
}

impl TestBlockSet {
    pub fn new() -> Self {
        Self {
            small_blocks: Vec::new(),
            large_blocks: Vec::new(),
            high_volume_blocks: Vec::new(),
            defi_blocks: Vec::new(),
            mixed_blocks: Vec::new(),
        }
    }

    /// Gets all blocks as a single vector
    pub fn all_blocks(&self) -> Vec<CachedBlock> {
        let mut all = Vec::new();
        all.extend(self.small_blocks.clone());
        all.extend(self.large_blocks.clone());
        all.extend(self.high_volume_blocks.clone());
        all.extend(self.defi_blocks.clone());
        all.extend(self.mixed_blocks.clone());
        all
    }

    /// Gets total block count
    pub fn total_count(&self) -> usize {
        self.small_blocks.len()
            + self.large_blocks.len()
            + self.high_volume_blocks.len()
            + self.defi_blocks.len()
            + self.mixed_blocks.len()
    }
}

/// Block type classification
#[derive(Debug, Clone, PartialEq)]
pub enum BlockType {
    Small,      // < 100 transactions
    Large,      // > 100KB
    HighVolume, // > 1000 transactions
    DeFi,       // High DeFi activity
    Mixed,      // General activity
}

/// Block characteristics for analysis
#[derive(Debug, Clone)]
pub struct BlockCharacteristics {
    pub block_type: BlockType,
    pub transaction_count: usize,
    pub size_bytes: usize,
    pub estimated_defi_ratio: f64,
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn cached_block_preserves_reward_partitions() {
        let rpc_block = serde_json::json!({
            "previousBlockhash": "previous",
            "blockhash": "current",
            "parentSlot": 40,
            "numRewardPartitions": 3,
            "blockTime": 1700000000,
            "blockHeight": 35
        });
        let block = serde_json::from_value(rpc_block.clone()).unwrap();
        let cached = CachedBlock::from_rpc(42, block).unwrap();

        assert_eq!(cached.parent_slot, 40);
        let stored: serde_json::Value = serde_json::from_slice(&cached.raw_data).unwrap();
        assert_eq!(stored, rpc_block);
    }

    #[test]
    fn test_solana_client_creation() {
        let client = SolanaBlockDataClient::new();
        assert_eq!(client.cached_blocks_count(), 0);
        assert_eq!(client.get_stats().blocks_fetched, 0);
    }

    #[test]
    fn test_devnet_client_creation() {
        let client = SolanaBlockDataClient::devnet();
        assert!(client.config.rpc_url.contains("devnet"));
    }

    #[test]
    fn test_test_block_set_creation() {
        let test_set = TestBlockSet::new();
        assert_eq!(test_set.total_count(), 0);
        assert!(test_set.all_blocks().is_empty());
    }

    #[test]
    fn classifies_only_unavailable_block_errors_as_missing() {
        use solana_client::rpc_request::RpcResponseErrorData;

        let response = |code| {
            ClientError::from(RpcError::RpcResponseError {
                code,
                message: "RPC error".into(),
                data: RpcResponseErrorData::Empty,
            })
        };
        for code in [-32004, -32007, -32009] {
            assert!(matches!(
                classify_rpc_error(42, response(code)),
                SolanaDataError::BlockNotFound(42)
            ));
        }
        assert!(matches!(
            classify_rpc_error(42, response(-32005)),
            SolanaDataError::RpcError(_)
        ));
        let transport = std::io::Error::other("connection failed");
        assert!(matches!(
            classify_rpc_error(42, transport.into()),
            SolanaDataError::RpcError(_)
        ));
    }

    #[tokio::test]
    async fn range_skips_unproduced_slots_and_preserves_missing_time() {
        use serde_json::json;
        use solana_client::rpc_request::RpcRequest;

        let mut client = SolanaBlockDataClient::with_config(SolanaClientConfig {
            cache_dir: None,
            ..Default::default()
        });
        client.rpc_client = RpcClient::new_mock_with_mocks(
            "succeeds".into(),
            [
                (RpcRequest::GetBlocks, json!([43])),
                (
                    RpcRequest::GetBlock,
                    json!({
                        "previousBlockhash": "previous",
                        "blockhash": "current",
                        "parentSlot": 40,
                        "blockTime": null
                    }),
                ),
            ]
            .into(),
        );
        let blocks = client.fetch_block_range(41, 43).await.unwrap();
        assert_eq!(blocks.len(), 1);
        assert_eq!(blocks[0].slot, 43);
        assert_eq!(blocks[0].block_time, None);
        assert_eq!(client.get_stats().rpc_requests, 2);
    }

    #[tokio::test]
    #[ignore = "requires a live Solana RPC endpoint"]
    async fn both_clients_fetch_across_a_skipped_slot() {
        let rpc_url = std::env::var("SOLANA_RPC_URL")
            .unwrap_or_else(|_| "https://api.devnet.solana.com".into());
        let client = crate::data::SolanaBlockClient::with_endpoint(&rpc_url);
        let mut data_client = SolanaBlockDataClient::with_config(SolanaClientConfig {
            rpc_url,
            cache_dir: None,
            ..Default::default()
        });
        let rpc = &data_client.rpc_client;
        let end = rpc.get_slot().await.unwrap();
        let produced = rpc
            .get_blocks_with_commitment(
                end.saturating_sub(50_000),
                Some(end),
                CommitmentConfig::finalized(),
            )
            .await
            .unwrap();
        let gap = produced
            .windows(2)
            .rev()
            .find(|pair| pair[1] > pair[0] + 1)
            .expect("expected a skipped slot in recent finalized history");
        for blocks in [
            client.fetch_block_range(gap[0], gap[1]).await.unwrap(),
            data_client.fetch_block_range(gap[0], gap[1]).await.unwrap(),
        ] {
            assert_eq!(blocks.iter().map(|b| b.slot).collect::<Vec<_>>(), gap);
            assert_eq!(blocks[1].parent_slot, gap[0]);
        }
    }
}
