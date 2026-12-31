# CLAUDE.md

> Block compression goes through `ProductionCompressor`, which wraps the
> blockchain-compression adapter. See the
> [current block compression API](../../crates/vault-core/src/compression/mod.rs)
> and [round-trip tests](../../crates/vault-core/tests/production_compression.rs).

This file provides guidance to Claude Code (claude.ai/code) when working with code in this repository.

## Project Overview

SolanaVault is a prototype blockchain data compression and storage system for Solana. An earlier version of this file claimed 1271:1 compression and 96% cost reduction; neither was measured on real data, and the codec behind the ratio is not lossless (see https://github.com/cryptuon/solanavault/issues/3). For current commands and layout, use `AGENTS.md` at the repo root.

## Build & Development Commands

### Core Commands
```bash
# Build entire workspace (recommended for development)
cargo build --release

# Quick syntax check without building
cargo check --workspace

# Run all tests
cargo test --workspace

# Run specific test module
cargo test compression_tests

# Run integration tests (requires network access)
cargo test --test compression_tests -- --ignored

```

### Demo Commands
```bash
# Full compression demo (synthetic data)
./target/release/vault-cli compress-demo --blocks 245000000:245001000

# Deploy compressed data to storage network
./target/release/vault-cli deploy-to-vault --compressed-blocks compressed_blocks.vault

# Cost analysis comparison
./target/release/vault-cli cost-analysis --blocks 1000000

# Start storage node
./target/release/vault-node --node-id test-node --debug

# Start RPC proxy (drop-in Solana RPC replacement)
./target/release/vault-rpc-proxy
```

### Compression Testing
```bash
# Round-trip tests for the production compressor
cargo test --test production_compression -- --nocapture
```

## Architecture Overview

### Core Components Structure
- **vault-core**: Central library containing all core algorithms and systems
- **vault-cli**: Command-line interface for network interaction and demos
- **vault-node**: Storage node implementation for the distributed network
- **vault-rpc-proxy**: Drop-in replacement for Solana RPC with historical data support

### vault-core Architecture
The core library is organized into 5 main layers:

1. **Compression Layer** (`crates/vault-core/src/compression/`)
   - **`mod.rs`**: `ProductionCompressor`, the production entry point
   - **`blockchain_compression_adapter.rs`**: adapter over the
     blockchain-compression library's lossless zstd Solana preset
   - **`traits.rs`**: `CompressionStrategy`, `CompressionError`, `CompressionVersion`

2. **Storage Layer** (`src/storage/`)
   - **StorageNode**: Individual node with capacity and reputation tracking
   - **StorageNetwork**: Manages 3+ node distributed storage with replication
   - **ReplicationStrategy**: 3x replication with 2/3 availability requirement

3. **Network Layer** (`src/network/`)
   - **P2P System**: `p2p.rs` - Peer discovery, mesh networking, reputation system
   - **Bootstrap Support**: Network discovery through bootstrap nodes

4. **Economics Layer** (`src/economics/`)
   - **Staking System**: `staking.rs` - Token staking, performance scoring, slashing
   - **Reward Distribution**: `rewards.rs` - Performance-based reward calculation

5. **Data Layer** (`src/data/`)
   - **SolanaBlockClient**: Interfaces with Solana RPC for block data
   - **BlockCache**: Caching layer for frequently accessed blocks

### Compression Details

`ProductionCompressor` wraps `BlockchainCompressionAdapter`, which delegates
to the blockchain-compression library's lossless zstd Solana preset. There
is no in-house pipeline any more — it was removed in #83. A block compressed
by one `ProductionCompressor` can be decoded by a fresh one, without any
state from the encoder; the round-trip tests in
`crates/vault-core/tests/production_compression.rs` cover that.

## Key Implementation Notes

### Compression Strategy Pattern
All compression algorithms implement the `CompressionStrategy` trait:
```rust
pub trait CompressionStrategy {
    fn compress(&self, data: &[u8]) -> Result<Vec<u8>, CompressionError>;
    fn decompress(&self, data: &[u8]) -> Result<Vec<u8>, CompressionError>;
    fn version(&self) -> CompressionVersion;
}
```

### Production Algorithm Usage
Use `ProductionCompressor` (wrapping the blockchain-compression adapter) for new code:
```rust
use vault_core::compression::{CompressionStrategy, ProductionCompressor};
let compressor = ProductionCompressor::new();
let compressed = compressor.compress(&block_data)?;
```

### Economic System Integration
The economics system requires performance metrics collection:
- **Uptime tracking**: Node availability percentage
- **Response time monitoring**: Average retrieval latency
- **Storage proofs**: Cryptographic proof of data possession
- **Success rate tracking**: Data retrieval success percentage

### Error Handling
The system uses `CompressionError` for all compression operations and `thiserror` for structured error handling throughout the codebase.

### Testing Strategy
- **Unit tests**: Embedded in each module with `#[cfg(test)]`
- **Integration tests**: In `crates/tests/` directory
- **Real data testing**: Tests marked with `#[ignore]` require network access
- **Performance benchmarks**: Use `-- --nocapture` to see detailed output

### Network Protocol
The P2P layer uses:
- **Peer discovery**: DHT-based routing with Kademlia-style lookups
- **Reputation system**: Performance-based peer scoring
- **Bootstrap nodes**: Initial network entry points
- **Mesh topology**: Full connectivity between storage nodes

This architecture enables SolanaVault to achieve its revolutionary compression ratios while maintaining data integrity and economic sustainability through carefully designed incentive mechanisms.