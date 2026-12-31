use proptest::prelude::*;
use vault_core::compression::{create_block_compressor, CompressionStrategy, ProductionCompressor};

proptest! {
    #[test]
    fn production_round_trips_arbitrary_bytes(block in prop::collection::vec(any::<u8>(), 0..=4096)) {
        let encoded = ProductionCompressor::new().compress(&block).unwrap();
        let decoded = ProductionCompressor::default().decompress(&encoded).unwrap();
        prop_assert_eq!(decoded, block);
    }
}

#[test]
fn round_trips_nonuniform_patterns_and_literal_markers() {
    // The old codec replaced these fields with IDs and discarded their bytes.
    let mut block: Vec<u8> = (0..64).chain(128..160).collect();
    block.extend_from_slice(&1_000_000_000u64.to_le_bytes());
    block.extend_from_slice(&[0xfc, 0xfd, 0xfe]);

    let encoded = ProductionCompressor::new()
        .compress_block_data(&block)
        .unwrap();
    let decoded = ProductionCompressor::new()
        .decompress_block_data(&encoded)
        .unwrap();
    assert_eq!(decoded, block);
}

#[test]
fn block_methods_interoperate_with_the_serving_codec() {
    let production = ProductionCompressor::new();
    let adapter = create_block_compressor();
    for block in [vec![], vec![0xfe], (0..=255).collect(), vec![0; 65536]] {
        let encoded = production.compress_block_data(&block).unwrap();
        assert_eq!(adapter.decompress(&encoded).unwrap(), block);

        let encoded = adapter.compress(&block).unwrap();
        assert_eq!(production.decompress_block_data(&encoded).unwrap(), block);
    }
}

#[test]
fn rejects_legacy_frames_instead_of_inventing_missing_patterns() {
    // Version 2, little-endian payload length, then raw DEFLATE of [0xfe, 1].
    // The signature with ID 1 was never stored.
    let legacy = [0x02, 4, 0, 0, 0, 0xfb, 0xc7, 0x08, 0x00];
    assert!(ProductionCompressor::new()
        .decompress_block_data(&legacy)
        .is_err());
}
