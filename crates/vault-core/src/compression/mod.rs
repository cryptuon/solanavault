//! Lossless block compression using the Solana presets in `blockchain-compression`.

pub mod blockchain_compression_adapter;
pub mod traits;

pub use blockchain_compression_adapter::{
    create_account_compressor, create_block_compressor, create_general_compressor,
    BlockchainCompressionAdapter,
};
pub use traits::{CompressionError, CompressionStrategy, CompressionVersion};

/// Compatibility name for the configurable adapter.
pub type BlockchainCompressor = BlockchainCompressionAdapter;

/// The block preset of [`BlockchainCompressionAdapter`] with the original
/// no-argument constructor and block methods. Each block can be decoded by
/// a fresh compressor, without any state from the encoder.
#[derive(Debug, Clone)]
pub struct ProductionCompressor(BlockchainCompressionAdapter);

impl ProductionCompressor {
    pub fn new() -> Self {
        Self(create_block_compressor())
    }

    pub fn compress_block_data(&self, data: &[u8]) -> Result<Vec<u8>, CompressionError> {
        self.compress(data)
    }

    pub fn decompress_block_data(&self, data: &[u8]) -> Result<Vec<u8>, CompressionError> {
        self.decompress(data)
    }
}

impl Default for ProductionCompressor {
    fn default() -> Self {
        Self::new()
    }
}

impl CompressionStrategy for ProductionCompressor {
    fn compress(&self, data: &[u8]) -> Result<Vec<u8>, CompressionError> {
        self.0.compress(data)
    }

    fn decompress(&self, data: &[u8]) -> Result<Vec<u8>, CompressionError> {
        self.0.decompress(data)
    }

    fn version(&self) -> CompressionVersion {
        self.0.version()
    }
}
