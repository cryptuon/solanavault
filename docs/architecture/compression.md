# Compression

SolanaVault has one production compression path. `ProductionCompressor`
(in `vault-core/src/compression/mod.rs`) wraps the blockchain-compression
adapter in `blockchain_compression_adapter.rs`, which uses that library's
lossless zstd Solana preset. The shared types live in `traits.rs`.

It is lossless and stateless: a block compressed by one
`ProductionCompressor` can be decoded by a fresh one, with no encoder
state carried between blocks.

The old in-house pipeline this page used to describe was removed in
[#83](https://github.com/cryptuon/solanavault/pull/83), which also covers
what users of the removed types should use instead
(`create_block_compressor()` and its `get_stats()` method). Files written
in the old format need to be regenerated from the original data.

For where compression sits in the system, see the
[architecture overview](overview.md). Compression ratios are not yet
benchmarked on real Solana data; see
[#7](https://github.com/cryptuon/solanavault/issues/7).
