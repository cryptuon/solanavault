use tempfile::tempdir;
use vault_core::data::{BlockCache, DataError, SolanaBlockClient};

// The blocking Solana RPC client uses block_in_place, which needs a multi-thread runtime.
#[tokio::test(flavor = "multi_thread")]
#[ignore = "requires a live Solana RPC endpoint (defaults to devnet)"]
async fn test_fetch_block_data() -> Result<(), DataError> {
    let endpoint = std::env::var("SOLANA_RPC_URL")
        .unwrap_or_else(|_| "https://api.devnet.solana.com".to_owned());
    let client = SolanaBlockClient::with_endpoint(&endpoint);
    let slot = client.get_latest_slot().await?;
    let block = client.fetch_block(slot).await?;
    assert_eq!(block.slot, slot);
    assert!(!block.raw_data.is_empty());

    let dir = tempdir()?;
    BlockCache::new(dir.path())?.put(block.clone())?;
    // Reopen the cache to exercise the on-disk round trip.
    let cached = BlockCache::new(dir.path())?
        .get(slot)
        .expect("fetched block should be cached");
    assert_eq!(cached.transaction_count, block.transaction_count);
    assert_eq!(cached.raw_data, block.raw_data);
    Ok(())
}
