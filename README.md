<p align="center">
  <picture>
    <source media="(prefers-color-scheme: dark)" srcset=".github/assets/banner-dark.svg">
    <img src=".github/assets/banner-light.svg" alt="SolanaVault: a storage network for Solana block history" width="100%">
  </picture>
</p>

<p align="center">
  <a href="https://github.com/cryptuon/solanavault/actions/workflows/ci.yml"><img src="https://github.com/cryptuon/solanavault/actions/workflows/ci.yml/badge.svg" alt="CI"></a>
  <a href="LICENSE"><img src="https://img.shields.io/badge/license-MIT-blue.svg" alt="License: MIT"></a>
  <a href="#project-status"><img src="https://img.shields.io/badge/status-research%20prototype-orange" alt="Status: research prototype"></a>
  <img src="https://img.shields.io/badge/token-none-lightgrey" alt="Token: none">
  <img src="https://img.shields.io/badge/rust-1.95.0-orange?logo=rust" alt="Rust 1.95.0 (pinned)">
  <a href="https://github.com/cryptuon/solanavault/issues?q=is%3Aopen+label%3A%22good+first+issue%22"><img src="https://img.shields.io/github/issues/cryptuon/solanavault/good%20first%20issue?label=good%20first%20issues" alt="Good first issues"></a>
  <a href="https://github.com/cryptuon/solanavault/discussions"><img src="https://img.shields.io/github/discussions/cryptuon/solanavault" alt="Discussions"></a>
</p>

<p align="center">
  <a href="https://docs.cryptuon.com/solanavault/">Docs</a> ·
  <a href="https://solanavault.cryptuon.com/">Website</a> ·
  <a href="https://github.com/orgs/cryptuon/projects/1">Roadmap board</a> ·
  <a href="https://github.com/cryptuon/solanavault/discussions">Discussions</a> ·
  <a href="CONTRIBUTING.md">Contributing</a> ·
  <a href="https://github.com/cryptuon/talent">Talent hub</a>
</p>

**Prototype DePIN storage network for Solana block history: compressed storage, P2P nodes, RPC proxy and Anchor programs.**

SolanaVault explores a cheaper home for Solana history: compress blocks and account data, hold them across independent
storage operators, and serve them back through the **standard Solana RPC API**, so apps don't learn a new interface.
It is for archive operators, indexers and DePIN researchers who want to work on decentralized history serving. Today it
is **mostly scaffolding**: the compression path and local storage work, while the P2P network, consensus, light client,
payments and on-chain programs are not real yet. Since Alpenglow (Votor) activated on Solana mainnet in epoch 1064 on
21 October 2026, votes are off-chain BLS messages rather than vote transactions inside blocks
([solana.com/upgrades/alpenglow](https://solana.com/upgrades/alpenglow)), so any storage figure for Solana history
needs to separate pre- and post-Alpenglow blocks.

<p align="center"><img src=".github/assets/terminal.svg" alt="Terminal session: the compression round-trip tests and the vault-core test suite passing, with ignored tests explained" width="860"></p>

> **Prototype.** Do not deploy it to mainnet or use it with real funds. Issues and PRs welcome.

## Project status

**Research prototype, not a working network.** Summary:

- **Works:** lossless zstd compression through `BlockchainCompressionAdapter` (wraps
  [`blockchain-compression`](https://github.com/cryptuon/blockchain-compression)); a local storage node.
- **Demo / simulation:** RPC proxies (return synthetic blocks), light client and payments (in-memory).
- **Scaffolding:** P2P transport and Kademlia DHT, consensus, Anchor programs.
- **Future of this repo:** folding SolanaVault into [StreamSync](https://github.com/cryptuon/streamsync) as its
  archive-node role, with compression coming from `blockchain-compression`, is under discussion. Share your view in
  [Discussions](https://github.com/cryptuon/solanavault/discussions).

| Area | State | Tracking |
|------|-------|----------|
| Compression (`BlockchainCompressionAdapter`, `ProductionCompressor`) | Lossless zstd, tested with arbitrary bytes | [#3](https://github.com/cryptuon/solanavault/issues/3), [#7](https://github.com/cryptuon/solanavault/issues/7) benchmark |
| Local storage node | Works, with compressed block files and a separate metadata index | [#8](https://github.com/cryptuon/solanavault/issues/8) |
| RPC proxies | Demo: return synthetic blocks, upstream never called | [#6](https://github.com/cryptuon/solanavault/issues/6) |
| P2P transport / Kademlia DHT | Scaffolding: no receive loop, routing table never filled | [#10](https://github.com/cryptuon/solanavault/issues/10) |
| Consensus | Scaffolding: unkeyed hashes as signatures, not verified | [#5](https://github.com/cryptuon/solanavault/issues/5) |
| Light client and payments | In-memory simulation | [#11](https://github.com/cryptuon/solanavault/issues/11) |
| Anchor programs (`programs/`) | Not deployable: placeholder IDs, known fund-loss bugs | [#4](https://github.com/cryptuon/solanavault/issues/4) |
| Upstream versions | Solana 1.18 crates, Anchor 0.29 (current: Agave 4.5, Anchor 1.2) | [#9](https://github.com/cryptuon/solanavault/issues/9) |

**Token:** none exists. The draft token code in this repo is not deployed and has no value. Whether SolanaVault ever has a token is for the community to decide by consensus; any token would be earned, never sold.

The order in which to make these real is open for discussion in [this RFC](https://github.com/cryptuon/solanavault/discussions/2).

**Performance:** no compression-ratio or latency figure is published yet. Earlier versions of this README quoted
"15-25:1", "13-85μs" and "95% storage savings". Those numbers came from synthetic blocks (every signature
`[0x01; 64]`), not real ledger data, and **have been withdrawn**. A reproducible benchmark on real post-Alpenglow
blocks is tracked in [#7](https://github.com/cryptuon/solanavault/issues/7).

## How it works

Solid boxes exist and run; dashed boxes are scaffolding, simulation or planned.

```mermaid
flowchart LR
    APP["Application using the standard Solana RPC"] --> PROXY["vault-rpc-proxy / vault-rpc-decentralized (crates/vault-rpc-proxy)"]
    PROXY -. "synthetic blocks today (#6)" .-> APP
    CLI["vault-cli (crates/vault-cli)"] --> ADAPTER
    NODE["vault-node (crates/vault-node)"] --> STORE["Local storage node (vault-core/src/storage/node.rs)"]
    STORE --> ADAPTER["BlockchainCompressionAdapter (vault-core/src/compression)"]
    ADAPTER --> BC["blockchain-compression crate (zstd, lossless)"]
    STORE --> DISK["Data directory (./vault-data)"]
    NODE -.-> NET["P2P transport, DHT, consensus (vault-core/src/network, scaffolding)"]
    PROXY -.-> LC["Light client and gateway payments (simulation)"]
    NET -.-> PROG["Anchor programs (programs/, draft, not deployable)"]
```

## Features

| Feature | Status | Link |
|---|---|---|
| Lossless zstd compression via `blockchain-compression` | ✅ works | [`blockchain_compression_adapter.rs`](crates/vault-core/src/compression/blockchain_compression_adapter.rs) |
| Local storage node with data directory | ✅ works (raw compressed bytes in `.vault`, metadata in `index.json`) | [#8](https://github.com/cryptuon/solanavault/issues/8) |
| Node TUI and web dashboard (feature flags) | 🚧 in progress, not in CI | [`crates/vault-node`](crates/vault-node/) |
| `getBlock` served from compressed local storage | 🚧 in progress | [#35](https://github.com/cryptuon/solanavault/issues/35) |
| RPC proxy calling a real upstream | 🚧 in progress (synthetic data today) | [#6](https://github.com/cryptuon/solanavault/issues/6) |
| Reproducible compression and latency benchmark | 📋 planned | [#7](https://github.com/cryptuon/solanavault/issues/7) |
| P2P transport and DHT that actually route | 📋 planned (scaffolding) | [#10](https://github.com/cryptuon/solanavault/issues/10) |
| Consensus with real ed25519 signatures | 📋 planned (scaffolding) | [#5](https://github.com/cryptuon/solanavault/issues/5) |
| Pay-per-read with x402 at the gateway | 📋 planned | [#42](https://github.com/cryptuon/solanavault/issues/42) |
| Deployable Anchor programs | 📋 planned (fund-loss bugs open) | [#4](https://github.com/cryptuon/solanavault/issues/4) |

## Quick start

Prerequisites: **Rust 1.95.0** (pinned in CI; newer compilers fail to build the Solana 1.18 crates,
[#9](https://github.com/cryptuon/solanavault/issues/9)) and the system packages `cmake`, `pkg-config`, `libssl-dev`
and `libudev-dev`. These steps mirror [`.github/workflows/ci.yml`](.github/workflows/ci.yml); tests need no network.

```bash
# Prerequisites (Debian/Ubuntu)
sudo apt-get install -y cmake pkg-config libssl-dev libudev-dev
curl --proto '=https' --tlsv1.2 -sSf https://sh.rustup.rs | sh
rustup toolchain install 1.95.0

# Clone, build and test (what CI runs)
git clone https://github.com/cryptuon/solanavault.git
cd solanavault
rustup override set 1.95.0
cargo build --workspace --all-targets
cargo test --workspace
```

A release build (`cargo build --release`) produces four binaries in `target/release/`: `vault-cli`, `vault-node`,
`vault-rpc-proxy` and `vault-rpc-decentralized`. The light client ships as a Rust module
([`vault-core::network::light_client`](crates/vault-core/src/network/light_client.rs)) consumed by the gateway and
proxy crates; a dedicated `vault-light-client` binary is planned but not yet built.

```bash
# Run a local storage node (100 GB capacity, data in ./vault-data)
./target/release/vault-node --capacity 107374182400

# Run the RPC proxy demo on http://127.0.0.1:3030 (returns synthetic block data, see #6)
./target/release/vault-rpc-proxy
curl -X POST http://localhost:3030 \
  -H "Content-Type: application/json" \
  -d '{"jsonrpc":"2.0","id":1,"method":"getBlock","params":[245000000]}'

# Or the decentralized-mode gateway demo
./target/release/vault-rpc-decentralized

# Compression demo using generated zero bytes and the zstd block preset (see #25)
./target/release/vault-cli compress-demo --blocks 245000000:245001000
```

`ProductionCompressor::new()` uses the same zstd block preset as `create_block_compressor()`.
The `compress_block_data` and `decompress_block_data` methods remain available.
Code that used the removed experimental codecs should switch to the adapter.
For statistics, call `get_stats()` on the adapter returned by `create_block_compressor()`.
Recompress any original data you still have. The old production format discarded pattern bytes,
so those values cannot be recovered from the compressed files alone.

`examples/economics_demo.rs` is not part of any package yet, so `cargo run --example economics_demo` does not build
([#31](https://github.com/cryptuon/solanavault/issues/31)).

Not covered by CI (check by hand if you touch them):

```bash
cargo build -p vault-node --features tui
cargo build -p vault-node --features dashboard   # needs crates/vault-node/dashboard-frontend/dist: npm install && npm run build
cd programs && anchor build                      # separate Anchor 0.29 workspace (#4, #9)
```

### Import Old Faithful history

[Old Faithful](https://github.com/rpcpool/yellowstone-faithful) publishes mainnet archives at
`https://files.old-faithful.net/<epoch>/epoch-<epoch>.car`. Stream a sample from epoch 950
or use a local path after downloading the file with `curl -fLO "$url"`.

```sh
url=https://files.old-faithful.net/950/epoch-950.car
./target/release/vault-cli import-car --car "$url" --data-dir ./history \
  --from-slot 410400001 --to-slot 410400010
```

Both limits are inclusive. The reader scans from the start to recover parent hashes and stops
at the upper bound. Omit both limits for the whole epoch. Each stored payload is the JSON
result of `getBlock` with full transactions, rewards, `encoding=json` and
`maxSupportedTransactionVersion=0`. If the first parent is outside the archive, import it
into the same directory first or pass its base58 hash with `--previous-blockhash`.
Otherwise the importer warns and writes a null previous hash. Missing archive timestamps
and heights remain null. Rewards retain archive order, which can differ from the
order returned by a public RPC.

Epoch 950 needs 673,160,075,022 bytes for the CAR alone. Streaming avoids this local copy.
Check another epoch's size in the denominator of `Content-Range` with
`curl -fsS -r 0-0 -D - -o /dev/null "$url"`. Budget separately for the data directory.
Sample several thousand slots, divide the reported stored bytes by blocks imported,
multiply by 432,000 slots for a recent epoch, and allow extra space for variation, the
index and filesystem overhead. Raw bytes count the uncompressed JSON. Stored bytes count
the actual block files including their storage wrappers. Skipped slots count gaps between
observed blocks in range and slots already indexed. Reruns reuse the index, which is
saved every 4,096 imported blocks and on exit, including after a read error.

## Project layout

```text
crates/
  vault-core/         library: compression adapter (works), storage, network (scaffolding), economics, memory, data
  vault-node/         storage node binary, optional TUI and web dashboard (dashboard-frontend/)
  vault-rpc-proxy/    vault-rpc-proxy and vault-rpc-decentralized (synthetic data today)
  vault-cli/          demos and tools (compress-demo)
  tests/              orphaned files that are never compiled (#14)
programs/             Anchor 0.29 draft programs: vault-token, vault-staking, vault-rewards, vault-governance (separate workspace)
examples/             economics_demo.rs (not wired into a package yet, #31)
docs/                 design notes and whitepapers
documentation/        MkDocs site published at docs.cryptuon.com/solanavault
test-data/            sample vault-node data directory
```

## Why this matters

Throughput keeps climbing, and the **state and history that throughput produces have to live somewhere**: today that
means expensive archive nodes and a handful of centralized RPC providers. Automated payments, on-chain and verifiable
AI, and high-frequency RWA settlement add machine-speed read traffic against exactly that historical and account data.

SolanaVault treats blockchain data storage as **shared infrastructure rather than a per-operator cost center**: a DePIN
network of storage operators would hold compressed data cooperatively, earn for serving it, and expose it through the
same RPC methods callers already use. It is deliberately narrow: not a new L1, a new VM, or a replacement RPC dialect,
but the **storage-and-retrieval layer beneath** the RPC you already run. See the [ROADMAP](./ROADMAP.md) for how it
would get from prototype to production-grade guarantees.

### The problem

- **State bloat**: account and history data grows faster than any single operator can economically hold
- **Storage costs**: data storage requirements keep growing
- **Archive nodes**: full historical access is expensive to run and expensive to rent
- **Performance**: slow retrieval of historical data is a bottleneck for agent-speed read workloads
- **Centralization**: over-reliance on a small set of centralized infrastructure providers
- **Developer access**: running full nodes for simple applications is expensive

### Design goals

These are goals; see [Status](#project-status) for what exists today.

- **Decentralized network**: P2P storage operators with NNG transport and Byzantine consensus, so no central authority owns the data (scaffolding)
- **Compression**: lossless zstd compression of blocks and account history to cut the storage bill (works; ratios not yet benchmarked)
- **Economic incentives**: pay-per-use reads, with gateway operators earning for serving them (simulation only)
- **Drop-in compatibility**: the standard Solana RPC API, so the storage layer changes and the surface does not (proxies are demos today)
- **Light client module**: embeddable logic so applications can verify responses without a full node (does not verify anything yet)
- **DHT discovery, reputation and automatic replication** (scaffolding)

### How SolanaVault compares

Honest tradeoffs against the two things teams do today to reach historical and account data:

| Approach | Storage cost | Read latency | Decentralization | What you give up |
|----------|-------------|--------------|------------------|------------------|
| **Run your own full archive node** | Very high (raw, uncompressed history on fast disk) | Fast locally | You control it, but it's a single point | Ongoing ops burden; you pay for 100% of the data even if you read 1% |
| **Centralized RPC provider** | None to you (priced into fees) | Fast, but rate-limited and metered | None: vendor owns availability | Vendor lock-in, egress/credit pricing, trust in a single operator |
| **SolanaVault (DePIN), goal** | Lower: compressed and shared across operators (ratio not yet benchmarked, [#7](https://github.com/cryptuon/solanavault/issues/7)) | Local reads from compressed storage; network reads not yet working | P2P operator set, no central authority (planned) | It's a prototype; the network, durability and incentive guarantees do not exist yet (see [Status](#project-status)) |

Even once built, SolanaVault would not automatically be the right answer for every workload. If you already run archive
nodes at scale and are happy with the cost, the win is smaller. The gains are largest for teams that read
historical/account data heavily but don't want to own an archive node, and for the DePIN thesis that no single party
*should* own it.

## Reference

### Core components

- **[vault-core](crates/vault-core/)**: core library (compression and storage work; network modules are scaffolding)
  - Both Solana data clients fetch produced blocks in an inclusive slot range and skip unavailable slots.
    `CachedBlock.raw_data` contains JSON for `UiConfirmedBlock`. Its `block_time` is optional, as in the RPC response.
  - P2P networking with NNG transport (prototype)
  - Kademlia DHT for peer discovery (prototype)
  - Byzantine consensus for data integrity (prototype, no real signatures yet)
  - Economic incentive systems (simulation)
  - Light client and gateway (simulation)
- **[vault-cli](crates/vault-cli/)**: network tools and compression demos
- **[vault-node](crates/vault-node/)**: storage node with consensus participation (consensus is scaffolding)
- **[vault-rpc-proxy](crates/vault-rpc-proxy/)**: dual-mode RPC proxy demo (returns synthetic data today, [#6](https://github.com/cryptuon/solanavault/issues/6))
  - `main.rs`: centralized mode
  - `decentralized_main.rs`: decentralized network mode
- **[programs/](programs/)**: Anchor 0.29 draft token and staking programs (research code; the earlier token design is withdrawn, [notice](https://docs.cryptuon.com/solanavault/architecture/tokenomics/); separate workspace; not deployable yet, [#4](https://github.com/cryptuon/solanavault/issues/4))

### System requirements

- **Rust**: 1.95.0, as pinned in CI. Newer compilers currently fail to build the Solana 1.18 crates ([#9](https://github.com/cryptuon/solanavault/issues/9)), and dependencies need at least about 1.88 ([#12](https://github.com/cryptuon/solanavault/issues/12)).
- **System packages**: `cmake`, `pkg-config`, `libssl-dev` (for the `nng` and OpenSSL builds), `libudev-dev`
- **Memory**: 4GB+ recommended
- **Storage**: SSD recommended
- **Network**: stable internet connection for blockchain data access

### Documentation

The full documentation site lives in [`documentation/`](documentation/) and is published at
**[docs.cryptuon.com/solanavault](https://docs.cryptuon.com/solanavault/)**. Product overview:
**[solanavault.cryptuon.com](https://solanavault.cryptuon.com/)**.

In-repo references:

- Getting started: [Quick Start Guide](docs/guides/getting-started.md), [Demo Guide](docs/guides/demo.md)
- Architecture: [System Overview](docs/architecture/overview.md), [Memory Management](docs/architecture/memory-management.md), [Compression Pipeline](docs/architecture/compression.md)
- API: [Core API](docs/api/core.md)
- Direction: [Roadmap](./ROADMAP.md), with the vision, milestones and the cheapest path to production
- Development: [Contributing Guide](docs/development/contributing.md) (code style, testing requirements, PR process, setup)

## Research

The design is written up in two whitepapers in this repo:
[`docs/whitepaper/main.pdf`](docs/whitepaper/main.pdf) and
[`docs/research/whitepaper/solanavault_whitepaper.pdf`](docs/research/whitepaper/solanavault_whitepaper.pdf)
(LaTeX sources alongside). Figures in them predate the withdrawal above and are not benchmarked.

## Contributing

There is plenty of well-scoped work, and the most valuable piece right now is small: one honest node serving `getBlock`
from compressed local storage ([#35](https://github.com/cryptuon/solanavault/issues/35)).

- Start with an issue labelled [`good first issue`](https://github.com/cryptuon/solanavault/issues?q=is%3Aopen+label%3A%22good+first+issue%22)
  or [`agent-ready`](https://github.com/cryptuon/solanavault/issues?q=is%3Aissue+is%3Aopen+label%3Aagent-ready)
  (each names the files involved and has "Done when" criteria).
- See everything that is planned on the [roadmap board](https://github.com/orgs/cryptuon/projects/1).
- Ask questions, or weigh in on the RFCs and the StreamSync merge, in [Discussions](https://github.com/cryptuon/solanavault/discussions).
- Read [CONTRIBUTING.md](CONTRIBUTING.md) for the PR flow and [AGENTS.md](AGENTS.md) for commands, layout and
  conventions (for coding agents and humans alike).
- Looking for a longer-term role? See the [Cryptuon talent hub](https://github.com/cryptuon/talent).

Cryptuon Research is community-driven, with no company behind it; mainnet launches and tokens happen only by community
consensus (see the [charter](https://github.com/cryptuon/.github/blob/main/CHARTER.md)).

## Contributors

Thanks to everyone who has contributed. Pick an issue labelled [`good first issue`](https://github.com/cryptuon/solanavault/issues?q=is%3Aopen+label%3A%22good+first+issue%22)
or browse the [roadmap board](https://github.com/orgs/cryptuon/projects/1) to join them.

[![Contributors](https://contrib.rocks/image?repo=cryptuon/solanavault)](https://github.com/cryptuon/solanavault/graphs/contributors)

See the [org-wide contributors wall](https://github.com/cryptuon/.github/blob/main/CONTRIBUTORS.md).

## License

Licensed under the **MIT** license (see [`LICENSE`](./LICENSE)).

---

## Part of Cryptuon Research

`solanavault` is one of [20 open-source blockchain-infrastructure projects](https://www.cryptuon.com/projects) from **[Cryptuon Research](https://www.cryptuon.com)**: blockchain theory, shipped as protocols.

**Related projects:** [blockchain-compression](https://blockchain-compression.cryptuon.com/) · [StreamSync](https://streamsync.cryptuon.com/) · [DataMgmt Node](https://datamgmtnode.cryptuon.com/)

Docs: [docs.cryptuon.com/solanavault](https://docs.cryptuon.com/solanavault/) · Contact: [contact@cryptuon.com](mailto:contact@cryptuon.com)
