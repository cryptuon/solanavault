//! # Compression Module
//!
//! Compression for Solana blockchain data.
//!
//! The supported, lossless path is [`BlockchainCompressionAdapter`], which wraps the
//! `blockchain-compression` crate (zstd). The in-house `v1`/`v2`/`v3`/`production_v3`
//! and `stage*` modules are experimental: `production_v3::PracticalMaxCompression`
//! (aliased as [`ProductionCompressor`]) does **not** round-trip, and several stage
//! tests fail. See <https://github.com/cryptuon/solanavault/issues/3>. No ratio quoted
//! in this module has been measured on real Solana data.

/// Stage 1: Structural compression algorithms
pub mod stage1;

/// Stage 2: Bot intelligence compression algorithms
pub mod stage2;

/// Stage 3: Machine learning compression algorithms
pub mod stage3;

/// Version 1 compression algorithm (experimental)
pub mod v1;

/// Version 2 compression algorithm (experimental)
pub mod v2;

/// Version 3 compression algorithm (experimental)
pub mod v3;

/// "Production" V3 algorithm. Experimental and not lossless; see issue #3
pub mod production_v3;

/// Common traits and types for compression
pub mod traits;

/// V1 vs V2 compression comparison (kept for compatibility)
pub mod v1_v2_comparison;

/// Hybrid compression algorithm (legacy)
pub mod hybrid_compression;

/// Optimized XGBoost compression (experimental)
pub mod optimized_xgboost;

/// XGBoost-based Stage 3 compression (experimental)
pub mod stage3_xgboost;

/// Blockchain-compression library adapter
pub mod blockchain_compression_adapter;

// Re-export core types for easy access
pub use traits::{CompressionStrategy, CompressionVersion, CompressionError};
pub use stage1::{Stage1Compressor, AccountDictionary, ProgramCluster, BlockhashDelta};
pub use stage2::{Stage2Compressor, PatternRecognizer, InstructionTemplateEngine, MetadataCompressor};
pub use v1::V1Compression;
pub use v2::V2Compression;
pub use v3::V3Compression;
pub use production_v3::PracticalMaxCompression;
pub use blockchain_compression_adapter::{
    BlockchainCompressionAdapter,
    create_block_compressor,
    create_account_compressor,
    create_general_compressor,
};

/// Legacy alias kept for compatibility. **Not lossless**; use [`BlockchainCompressor`]
/// for anything you need back. See <https://github.com/cryptuon/solanavault/issues/3>.
pub type ProductionCompressor = PracticalMaxCompression;

/// New blockchain compression adapter - use this for new code
pub type BlockchainCompressor = BlockchainCompressionAdapter;