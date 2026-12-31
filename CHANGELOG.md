# Changelog

All notable changes to this project are documented in this file.

The format is based on [Keep a Changelog](https://keepachangelog.com/en/1.1.0/),
and this project adheres to [Semantic Versioning](https://semver.org/spec/v2.0.0.html).

## [Unreleased]

No version has been tagged yet. SolanaVault is a prototype: the compression path and local storage work; the P2P network, consensus, light client, payments and on-chain programs are scaffolding.

### Added

- Block compression for Solana history using the `blockchain-compression` adapter.
- Local storage, a storage node, a CLI and an RPC proxy (`vault-core`, `vault-node`, `vault-cli`, `vault-rpc-proxy`).
- Anchor program scaffolding under `programs/`.
- GitHub Actions CI on Rust 1.95.0.

### Changed

- Rewards are paid by score times stake (#37).
- The VAULT token design was withdrawn from the docs and whitepapers; the project has no token.
- Unbacked performance claims were removed and the docs state the prototype status.
- The project is MIT-licensed throughout (manifest, README and LICENSE).

### Fixed

- `ProductionCompressor` and `compress-demo` now use the lossless zstd adapter. Removed the experimental codecs that discarded block data (#3).
- Correct dashboard message rates after idle intervals (#55).
- Stake accounting in `vault-core` economics (#37).
- A deadlock in `PerformanceTracker::get_latency_stats`.
- Correct nearest-rank latency percentiles for small sample sets (#56).
- `blockchain-compression` is resolved via git instead of a broken absolute path.
- Expire cached blocks based on insertion time, not historical block timestamps (#59).

[Unreleased]: https://github.com/cryptuon/solanavault/commits/main
