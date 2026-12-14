# SolanaVault

> **Prototype.** SolanaVault is an early prototype, not a working network. The
> compression path and local storage work; the P2P network, consensus, light
> client, payments and on-chain programs are scaffolding (see
> [Project status](#project-status)). Do not deploy it to mainnet or use it with
> real funds. Issues and PRs welcome.

<div align="center">
  <h3>Prototype DePIN storage network for Solana block history</h3>

  [![CI](https://github.com/cryptuon/solanavault/actions/workflows/ci.yml/badge.svg)](https://github.com/cryptuon/solanavault/actions)
  [![License](https://img.shields.io/badge/License-MIT-blue.svg)](LICENSE)
  [![Status](https://img.shields.io/badge/status-prototype-orange.svg)](#project-status)
</div>

**[🌐 Site](https://solanavault.cryptuon.com/) · [📚 Docs](https://docs.cryptuon.com/solanavault/) · [🗺️ Roadmap](./ROADMAP.md) · [🔬 Cryptuon Research](https://github.com/cryptuon)**

## Overview

SolanaVault is a **prototype of a decentralized (DePIN) compression and storage network for Solana blockchain data**. The goal: compress blocks and account history, hold them across a peer-to-peer network of independent operators, and serve them back through the **standard Solana RPC API**, so archival storage gets cheaper without apps learning a new interface.

Today the repository contains a working compression and local-storage path (zstd via [`blockchain-compression`](https://github.com/cryptuon/blockchain-compression)), node and dashboard binaries, and early scaffolding for the network, consensus, payments and Anchor programs. Compression ratios and retrieval latency have not yet been measured on real blocks; a reproducible benchmark is tracked in [#7](https://github.com/cryptuon/solanavault/issues/7).

## Project status

| Area | State | Tracking |
|------|-------|----------|
| Compression (`BlockchainCompressionAdapter`, zstd) | Works, byte-exact roundtrip on test data | [#7](https://github.com/cryptuon/solanavault/issues/7) benchmark |
| In-house compression pipeline (`v1`-`v3`, `stage1`-`3`, `ProductionCompressor`) | Experimental, **not lossless**; 18 tests ignored | [#3](https://github.com/cryptuon/solanavault/issues/3), [RFC](https://github.com/cryptuon/solanavault/discussions/1) |
| Local storage node | Works, but double-compresses and stores JSON | [#8](https://github.com/cryptuon/solanavault/issues/8) |
| RPC proxies | Demo: return synthetic blocks, upstream never called | [#6](https://github.com/cryptuon/solanavault/issues/6) |
| P2P transport / Kademlia DHT | Scaffolding: no receive loop, routing table never filled | [#10](https://github.com/cryptuon/solanavault/issues/10) |
| Consensus | Scaffolding: unkeyed hashes as signatures, not verified | [#5](https://github.com/cryptuon/solanavault/issues/5) |
| Light client and payments | In-memory simulation | [#11](https://github.com/cryptuon/solanavault/issues/11) |
| Anchor programs (`programs/`) | Not deployable: placeholder IDs, known fund-loss bugs | [#4](https://github.com/cryptuon/solanavault/issues/4) |
| Upstream versions | Solana 1.18 crates, Anchor 0.29 (current: Agave 4.5, Anchor 1.2) | [#9](https://github.com/cryptuon/solanavault/issues/9) |

**Token:** none exists. The draft token code in this repo is not deployed and has no value. Whether SolanaVault ever has a token is for the community to decide by consensus; any token would be earned, never sold.

The order in which to make these real is open for discussion in [this RFC](https://github.com/cryptuon/solanavault/discussions/2).

## Why This Matters in 2026

Two forces are colliding on Solana. Throughput keeps climbing, and the **state and history that throughput produces have to live somewhere** — today that means expensive archive nodes and a handful of centralized RPC providers. At the same time, the **agent economy** (automated payments, on-chain and verifiable AI, high-frequency RWA settlement) is generating machine-speed read traffic against exactly that historical and account data. State bloat is no longer a tomorrow problem; it is the tax on every indexer, explorer, and inference pipeline running today.

SolanaVault treats blockchain data storage as **shared infrastructure rather than a per-operator cost center**. Instead of every team paying to run — or renting from someone who runs — a full archive node, a **DePIN network of storage operators** holds compressed data cooperatively, earns for serving it, and exposes it through the same RPC methods callers already use. That is the DePIN-storage and state-scaling thesis in one sentence: **push archival and state off the critical path, keep the read surface identical, and let an incentive layer — not a data center — pay for durability.**

This is deliberately narrow. SolanaVault is not a new L1, a new VM, or a replacement RPC dialect. It is meant to be the **storage-and-retrieval layer beneath** the RPC you already run. See the [ROADMAP](./ROADMAP.md) for how it gets from prototype to production-grade guarantees.

The data itself is changing too. Since Alpenglow (Votor) activated on Solana mainnet in epoch 1064 on 21 October 2026, validator votes are BLS messages exchanged off-chain rather than vote transactions inside blocks ([solana.com/upgrades/alpenglow](https://solana.com/upgrades/alpenglow)). Any storage or compression figure for Solana history needs to separate pre- and post-Alpenglow blocks.

## The Problem

Solana's rapid growth creates significant infrastructure challenges:
- **State bloat**: Throughput growth means account and history data grows faster than any single operator can economically hold
- **Storage costs**: Exponentially growing data storage requirements
- **Archive nodes**: Full historical access is expensive to run and expensive to rent
- **Performance**: Slow retrieval of historical blockchain data — a bottleneck for agent-speed read workloads
- **Centralization**: Over-reliance on a small set of centralized infrastructure providers
- **Developer access**: Expensive to run full nodes for simple applications

## Design goals

SolanaVault is designed as a **decentralized economy (DePIN)** for blockchain data access. These are goals; see [Project status](#project-status) for what exists today.

- **Decentralized network**: P2P storage operators with NNG transport and Byzantine consensus, so no central authority owns the data (scaffolding)
- **Compression**: lossless zstd compression of blocks and account history to cut the storage bill (works; ratios not yet benchmarked)
- **Economic incentives**: pay-per-use reads, with gateway operators earning for serving them (simulation only)
- **Drop-in compatibility**: the standard Solana RPC API, so the storage layer changes and the surface does not (proxies are demos today)
- **Light client module**: embeddable logic so applications can verify responses without a full node (does not verify anything yet)
- **DHT discovery, reputation and automatic replication** (scaffolding)

## Quick Start

### Build
```bash
# Build the project
cargo build --release
```

The release build produces four binaries in `target/release/`:
`vault-cli`, `vault-node`, `vault-rpc-proxy`, `vault-rpc-decentralized`.
The light client currently ships as a Rust module
([`vault-core::network::light_client`](crates/vault-core/src/network/light_client.rs))
consumed by the gateway and proxy crates; a dedicated `vault-light-client`
binary is planned but not yet built.

### For Network Operators
```bash
# Run the decentralized RPC proxy / gateway
./target/release/vault-rpc-decentralized

# Or participate in storage/consensus as a full node
./target/release/vault-node --capacity 107374182400  # 100GB
```

### Test the Network
```bash
# Run economics demo
cargo run --example economics_demo

# Test compression
./target/release/vault-cli compress-demo --blocks 245000000:245001000

# Direct API test (the proxy currently returns synthetic block data, see #6)
curl -X POST http://localhost:3030 \
  -H "Content-Type: application/json" \
  -d '{"jsonrpc":"2.0","id":1,"method":"getBlock","params":[245000000]}'
```

## Performance

No compression-ratio or latency figure is published yet. Earlier versions of this README quoted "15-25:1", "13-85μs" and "95% storage savings". Those numbers came from synthetic blocks (every signature `[0x01; 64]`), not real ledger data, and have been withdrawn. A reproducible benchmark on real post-Alpenglow blocks is tracked in [#7](https://github.com/cryptuon/solanavault/issues/7).

## How SolanaVault Compares

Honest tradeoffs against the two things teams do today to reach historical and account data:

| Approach | Storage cost | Read latency | Decentralization | What you give up |
|----------|-------------|--------------|------------------|------------------|
| **Run your own full archive node** | Very high (raw, uncompressed history on fast disk) | Fast locally | You control it, but it's a single point | Ongoing ops burden; you pay for 100% of the data even if you read 1% |
| **Centralized RPC provider** | None to you (priced into fees) | Fast, but rate-limited and metered | None — vendor owns availability | Vendor lock-in, egress/credit pricing, trust in a single operator |
| **SolanaVault (DePIN), goal** | Lower: compressed and shared across operators (ratio not yet benchmarked, [#7](https://github.com/cryptuon/solanavault/issues/7)) | Local reads from compressed storage; network reads not yet working | P2P operator set, no central authority (planned) | It's a prototype; the network, durability and incentive guarantees do not exist yet (see [Project status](#project-status)) |

Even once built, SolanaVault would not automatically be the right answer for every workload. If you already run archive nodes at scale and are happy with the cost, the win is smaller. The gains are largest for teams that read historical/account data heavily but don't want to own an archive node — and for the DePIN thesis that no single party *should* own it.

## Decentralized Network Architecture

```
┌─────────────────┐    ┌──────────────────┐    ┌─────────────────┐
│   Applications  │────│   Light Client   │────│  Gateway Nodes  │
│  (unchanged)    │    │  (pay-per-use)   │    │ (earn revenue)  │
└─────────────────┘    └──────────────────┘    └─────────────────┘
         │                       │                       │
         ▼                       ▼                       ▼
┌─────────────────────────────────────────────────────────────────┐
│                 Decentralized SolanaVault Network              │
├─────────────────┬─────────────────┬─────────────────────────────┤
│ NNG Transport   │ Kademlia DHT    │ Byzantine Consensus         │
│ • P2P Messaging │ • Peer Discovery│ • Data Integrity           │
│ • Binary Protocol│ • Content Routing│ • Reputation System       │
│ • μs Latency    │ • Auto-Discovery│ • Economic Incentives      │
├─────────────────┼─────────────────┼─────────────────────────────┤
│ Compression     │ Memory Mgmt     │ Storage Network             │
│ • zstd (lossless)│ • Smart Caching │ • Distributed Replication  │
│ • ML Optimization│ • Payment Channels│ • Consensus Rewards       │
│ • Pattern Recognition│ • Cost Optimization│ • Automatic Scaling    │
└─────────────────┴─────────────────┴─────────────────────────────┘
```

## Core Components

- **[vault-core](crates/vault-core/)**: core library (compression and storage work; network modules are scaffolding)
  - P2P networking with NNG transport (prototype)
  - Kademlia DHT for peer discovery (prototype)
  - Byzantine consensus for data integrity (prototype, no real signatures yet)
  - Economic incentive systems (simulation)
  - Light client and gateway (simulation)
- **[vault-cli](crates/vault-cli/)**: Network tools and compression demos
- **[vault-node](crates/vault-node/)**: Full storage node with consensus participation
- **[vault-rpc-proxy](crates/vault-rpc-proxy/)**: Dual-mode RPC proxy demo (returns synthetic data today, [#6](https://github.com/cryptuon/solanavault/issues/6))
  - `main.rs`: centralized mode
  - `decentralized_main.rs`: decentralized network mode
- **[programs/](programs/)**: Anchor 0.29 draft token and staking programs (research code; the earlier token design is withdrawn, [notice](https://docs.cryptuon.com/solanavault/architecture/tokenomics/); separate workspace; not deployable yet, [#4](https://github.com/cryptuon/solanavault/issues/4))

## System Requirements

- **Rust**: 1.95.0, as pinned in CI. Newer compilers currently fail to build the Solana 1.18 crates ([#9](https://github.com/cryptuon/solanavault/issues/9)), and dependencies need at least about 1.88 ([#12](https://github.com/cryptuon/solanavault/issues/12)).
- **System packages**: `cmake`, `pkg-config`, `libssl-dev` (for the `nng` and OpenSSL builds)
- **Memory**: 4GB+ recommended for production workloads
- **Storage**: SSD recommended for optimal performance
- **Network**: Stable internet connection for blockchain data access

## Development

```bash
# Prerequisites
curl --proto '=https' --tlsv1.2 -sSf https://sh.rustup.rs | sh
rustup toolchain install 1.95.0 && rustup override set 1.95.0

# Clone and build
git clone https://github.com/cryptuon/solanavault.git
cd solanavault
cargo build --release

# Run the tests (what CI runs)
cargo test --workspace

# Start development node
cargo run -p vault-node

# Run RPC proxy for testing
cargo run -p vault-rpc-proxy
```

## Documentation

The full documentation site lives in [`documentation/`](documentation/) and is
published at **[docs.cryptuon.com/solanavault](https://docs.cryptuon.com/solanavault/)**.
Marketing copy and product overview: **[solanavault.cryptuon.com](https://solanavault.cryptuon.com/)**.

In-repo references:

### 📚 Getting Started
- **[Quick Start Guide](docs/guides/getting-started.md)** - Get up and running quickly
- **[Demo Guide](docs/guides/demo.md)** - Interactive demonstrations

### 🏗️ Architecture
- **[System Overview](docs/architecture/overview.md)** - High-level architecture
- **[Memory Management](docs/architecture/memory-management.md)** - Advanced memory systems
- **[Compression Pipeline](docs/architecture/compression.md)** - Multi-stage compression

### 🔧 API Reference
- **[Core API](docs/api/core.md)** - Core library interfaces

### 🗺️ Direction
- **[Roadmap](./ROADMAP.md)** - Vision, milestones, and the cheapest path to production

### 👨‍💻 Development
- **[Contributing](docs/development/contributing.md)** - Contribution guidelines

## Contributing

We welcome contributions. Open work is on the [roadmap board](https://github.com/orgs/cryptuon/projects/1) and in issues labelled [`good first issue`](https://github.com/cryptuon/solanavault/labels/good%20first%20issue) and [`agent-ready`](https://github.com/cryptuon/solanavault/labels/agent-ready). Start with [CONTRIBUTING.md](CONTRIBUTING.md) and [AGENTS.md](AGENTS.md); the longer [Contributing Guide](docs/development/contributing.md) covers:

- Code style and conventions
- Testing requirements
- Pull request process
- Development setup

## Contributors

Thanks to everyone who has contributed. Pick an issue labelled [`good first issue`](https://github.com/cryptuon/solanavault/issues?q=is%3Aopen+label%3A%22good+first+issue%22)
or browse the [roadmap board](https://github.com/orgs/cryptuon/projects/1) to join them.

[![Contributors](https://contrib.rocks/image?repo=cryptuon/solanavault)](https://github.com/cryptuon/solanavault/graphs/contributors)

See the [org-wide contributors wall](https://github.com/cryptuon/.github/blob/main/CONTRIBUTORS.md).

## License

Licensed under the **MIT** license (see [`LICENSE`](./LICENSE)).

---

<div align="center">
  <em>Open source prototype, under active development. Issues and PRs welcome.</em>
</div>

---

## Part of Cryptuon Research

`solanavault` is one of [20 open-source blockchain-infrastructure projects](https://www.cryptuon.com/projects) from **[Cryptuon Research](https://www.cryptuon.com)** — blockchain theory, shipped as protocols.

**Related projects:** [blockchain-compression](https://blockchain-compression.cryptuon.com/) · [StreamSync](https://streamsync.cryptuon.com/) · [DataMgmt Node](https://datamgmtnode.cryptuon.com/)

Docs: [docs.cryptuon.com/solanavault](https://docs.cryptuon.com/solanavault/) · Contact: [contact@cryptuon.com](mailto:contact@cryptuon.com)