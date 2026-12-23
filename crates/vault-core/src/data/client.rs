//! # Solana Block Client
//!
//! Client for fetching real Solana block data from RPC endpoints.

use super::solana_client::{classify_rpc_error, SolanaDataError};
use super::types::{CachedBlock, DataError};
use solana_client::nonblocking::rpc_client::RpcClient;
use solana_sdk::commitment_config::CommitmentConfig;
use solana_transaction_status::UiTransactionEncoding;

/// Client for fetching Solana block data
pub struct SolanaBlockClient {
    rpc_client: RpcClient,
    commitment: CommitmentConfig,
}

impl SolanaBlockClient {
    /// Create a new client with the default mainnet RPC endpoint
    pub fn new() -> Self {
        Self::with_endpoint("https://api.mainnet-beta.solana.com")
    }

    /// Create a new client with a custom RPC endpoint
    pub fn with_endpoint(endpoint: &str) -> Self {
        let rpc_client =
            RpcClient::new_with_commitment(endpoint.to_string(), CommitmentConfig::confirmed());

        Self {
            rpc_client,
            commitment: CommitmentConfig::confirmed(),
        }
    }

    /// Fetch a single block by slot
    pub async fn fetch_block(&self, slot: u64) -> Result<CachedBlock, DataError> {
        log::info!("Fetching block at slot {}", slot);

        let block = self
            .rpc_client
            .get_block_with_config(
                slot,
                solana_client::rpc_config::RpcBlockConfig {
                    encoding: Some(UiTransactionEncoding::Json),
                    transaction_details: Some(solana_transaction_status::TransactionDetails::Full),
                    rewards: Some(true),
                    commitment: Some(self.commitment),
                    max_supported_transaction_version: Some(1),
                },
            )
            .await
            .map_err(|error| match classify_rpc_error(slot, error) {
                SolanaDataError::BlockNotFound(slot) => DataError::BlockNotFound(slot),
                SolanaDataError::RpcError(error) => DataError::RpcClient(error.to_string()),
                other => DataError::RpcClient(other.to_string()),
            })?;

        Ok(CachedBlock::from_rpc(slot, block)?)
    }

    /// Fetch a range of blocks
    pub async fn fetch_block_range(
        &self,
        start_slot: u64,
        end_slot: u64,
    ) -> Result<Vec<CachedBlock>, DataError> {
        let mut blocks = Vec::new();

        if start_slot > end_slot {
            return Ok(blocks);
        }
        let slots = self
            .rpc_client
            .get_blocks_with_commitment(start_slot, Some(end_slot), self.commitment)
            .await
            .map_err(|e| DataError::RpcClient(e.to_string()))?;

        for slot in slots {
            match self.fetch_block(slot).await {
                Ok(block) => {
                    log::debug!("Successfully fetched block {}", slot);
                    blocks.push(block);
                }
                Err(DataError::BlockNotFound(_)) => {
                    log::warn!("Block {} not found, skipping", slot);
                    continue;
                }
                Err(e) => {
                    log::error!("Failed to fetch block {}: {}", slot, e);
                    return Err(e);
                }
            }

            // Add small delay to avoid rate limiting
            tokio::time::sleep(tokio::time::Duration::from_millis(50)).await;
        }

        log::info!(
            "Successfully fetched {} blocks from range {}-{}",
            blocks.len(),
            start_slot,
            end_slot
        );

        Ok(blocks)
    }

    /// Get the latest slot
    pub async fn get_latest_slot(&self) -> Result<u64, DataError> {
        self.rpc_client
            .get_slot()
            .await
            .map_err(|e| DataError::RpcClient(e.to_string()))
    }

    /// Get a range of recent blocks (last N blocks)
    pub async fn fetch_recent_blocks(&self, count: usize) -> Result<Vec<CachedBlock>, DataError> {
        let latest_slot = self.get_latest_slot().await?;
        let start_slot = latest_slot.saturating_sub(count as u64);

        self.fetch_block_range(start_slot, latest_slot).await
    }

    /// Estimate the serialized size of a block
    fn estimate_block_size(&self, block_data: &[u8]) -> usize {
        block_data.len()
    }

    /// Check if a block exists at the given slot
    pub async fn block_exists(&self, slot: u64) -> bool {
        self.rpc_client
            .get_block_with_config(
                slot,
                solana_client::rpc_config::RpcBlockConfig {
                    encoding: Some(UiTransactionEncoding::Json),
                    transaction_details: Some(solana_transaction_status::TransactionDetails::None),
                    rewards: Some(false),
                    commitment: Some(self.commitment),
                    max_supported_transaction_version: Some(1),
                },
            )
            .await
            .is_ok()
    }

    /// Find a good range of blocks for testing (blocks with high transaction count)
    pub async fn find_high_activity_blocks(
        &self,
        search_range: u64,
        min_transactions: usize,
    ) -> Result<Vec<u64>, DataError> {
        let latest_slot = self.get_latest_slot().await?;
        let start_slot = latest_slot.saturating_sub(search_range);
        let mut high_activity_slots = Vec::new();

        log::info!(
            "Searching for high-activity blocks in range {}-{} (min {} transactions)",
            start_slot,
            latest_slot,
            min_transactions
        );

        for slot in start_slot..=latest_slot {
            // Fetch actual block for analysis
            match self.fetch_block(slot).await {
                Ok(cached_block) => {
                    if cached_block.transaction_count >= min_transactions {
                        high_activity_slots.push(slot);
                        log::debug!(
                            "Found high-activity block {} with {} transactions",
                            slot,
                            cached_block.transaction_count
                        );
                    }
                }
                Err(_) => {
                    // Skip blocks that don't exist or can't be fetched
                    continue;
                }
            }

            // Limit search to avoid too many API calls
            if high_activity_slots.len() >= 10 {
                break;
            }

            tokio::time::sleep(tokio::time::Duration::from_millis(100)).await;
        }

        Ok(high_activity_slots)
    }
}

impl Default for SolanaBlockClient {
    fn default() -> Self {
        Self::new()
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use serde_json::json;
    use solana_client::rpc_request::RpcRequest;
    use solana_transaction_status::UiConfirmedBlock;

    #[tokio::test]
    async fn range_fetches_only_produced_slots_and_preserves_rpc_block() {
        let response = json!({
            "previousBlockhash": "previous",
            "blockhash": "current",
            "parentSlot": 40,
            "blockTime": 1700000000,
            "blockHeight": 25,
            "transactions": [{"transaction": ["AQID", "base64"], "meta": null, "version": 1}]
        });
        let client = SolanaBlockClient {
            rpc_client: RpcClient::new_mock_with_mocks(
                "succeeds".into(),
                [
                    (RpcRequest::GetBlocks, json!([43])),
                    (RpcRequest::GetBlock, response.clone()),
                ]
                .into(),
            ),
            commitment: CommitmentConfig::confirmed(),
        };
        let blocks = client.fetch_block_range(41, 43).await.unwrap();
        assert_eq!(blocks.len(), 1);
        let block = &blocks[0];
        assert_eq!(block.slot, 43);
        assert_eq!(block.parent_slot, 40);
        assert_eq!(block.block_hash, "current");
        assert_eq!(block.transaction_count, 1);
        assert_eq!(block.block_time, Some(1700000000));

        let dir = tempfile::tempdir().unwrap();
        let mut cache = crate::data::BlockCache::new(dir.path()).unwrap();
        cache.put(block.clone()).unwrap();
        assert!(cache.contains(43));
        let mut reopened = crate::data::BlockCache::new(dir.path()).unwrap();
        let block = reopened.get(43).unwrap();
        assert_eq!(block.block_time, Some(1700000000));
        let decoded: UiConfirmedBlock = serde_json::from_slice(&block.raw_data).unwrap();
        assert_eq!(
            decoded,
            serde_json::from_value::<UiConfirmedBlock>(response).unwrap()
        );
    }
}
