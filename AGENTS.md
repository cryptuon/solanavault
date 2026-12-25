# AGENTS.md

Notes for coding agents (and humans) working on SolanaVault, a prototype DePIN storage network for Solana block history, written in Rust.

Read the [project status](README.md#project-status) table first. Much of `vault-core/src/network/` and all of `programs/` is scaffolding; do not assume a module works because it has a name and tests.

## Commands

These match `.github/workflows/ci.yml`. CI pins **Rust 1.95.0**: newer compilers fail to build the Solana 1.18 crates (#9).

```sh
rustup override set 1.95.0                 # once per checkout
cargo build --workspace --all-targets      # build everything, including examples
cargo test --workspace                     # all tests; network-free
cargo test -p vault-core                   # one crate
cargo test -p vault-core -- --include-ignored   # includes live RPC and known failures (#3)
cargo test -p vault-core --test live_rpc -- --ignored   # live RPC only (defaults to devnet)
cargo run --example economics_demo         # simulation demo
```

System packages: `cmake`, `pkg-config`, `libssl-dev` (the `nng` crate builds NNG from source).

Not covered by CI (check by hand if you touch them):

```sh
cargo build -p vault-node --features tui
cargo build -p vault-node --features dashboard   # needs crates/vault-node/dashboard-frontend/dist: npm install && npm run build
cd programs && anchor build                      # separate Anchor 0.29 workspace (#4, #9)
```

## Layout

- `crates/vault-core/`: the library.
  - `compression/blockchain_compression_adapter.rs`: the supported, lossless compressor (wraps the `blockchain-compression` git crate).
  - `compression/{v1,v2,v3,production_v3,stage1,stage2,stage3,...}`: experimental in-house pipeline, **not lossless** (#3, RFC in discussion #1).
  - `storage/`: local storage node (`node.rs`); `replication.rs` is config only.
  - `network/`: transport (NNG), discovery (DHT), consensus, gateway, light client, TLS config. Prototype quality (#5, #10, #11).
  - `memory/`: caches, memory pool, metrics. `dashboard/`: `NodeDashboardApi` shared by the TUI and web UI.
  - `data/`: Solana RPC client wrappers (blocking 1.18 client, #9).
  - `tests/`: integration tests.
- `crates/vault-node/`: storage node binary, with optional `tui` (ratatui) and `dashboard` (axum + Vue in `dashboard-frontend/`) features.
- `crates/vault-rpc-proxy/`: `vault-rpc-proxy` (`main.rs`) and `vault-rpc-decentralized` (`decentralized_main.rs`). Both return synthetic data today (#6).
- `crates/vault-cli/`: demos and tools (`compress-demo`).
- `crates/tests/`: orphaned files that are never compiled (#14).
- `programs/`: Anchor programs (`vault-token`, `vault-staking`, `vault-rewards`, `vault-governance`). Separate workspace, placeholder program IDs, known fund-loss bugs (#4).
- `docs/`: design notes and whitepaper. `documentation/`: mkdocs site published at https://docs.cryptuon.com/solanavault/.

## Conventions

- Compression must be byte-exact lossless. Test roundtrips with `assert_eq!` on bytes, never with length tolerances.
- Tests must not touch the network. Live RPC tests go behind `#[ignore]` and read `SOLANA_RPC_URL`, defaulting to devnet.
- Do not add hard-coded metrics, node counts or "verified" flags to API responses. Compute them or leave them out.
- Do not use blocking RPC or NNG calls inside `async fn`. Use the nonblocking client or `spawn_blocking`.
- Anything cryptographic (vote signatures, payments) uses real keys and real verification (ed25519). No hash-as-signature.
- Keep GitHub Actions pinned by commit SHA, as in the existing workflow.

## Do not touch

- Performance or compression figures in `README.md`, `ROADMAP.md`, `docs/` or `documentation/`. Do not add numbers without a reproducible benchmark in the repo (#7).
- `programs/` deployment: never run `programs/scripts/deploy.sh` against mainnet, and never commit keypairs (`*-keypair.json`, `id.json`). Devnet or localnet only.
- The `#[ignore = "... issues/3"]` attributes, unless your change makes that test pass or removes its code.
- The whitepaper sources and PDFs under `docs/whitepaper/` and `docs/research/whitepaper/`.

## Picking work

- Look for issues labelled [`agent-ready`](https://github.com/cryptuon/solanavault/issues?q=is%3Aissue+is%3Aopen+label%3Aagent-ready): they name the files involved and list "Done when" criteria.
- All open work is on the roadmap board: https://github.com/orgs/cryptuon/projects/1
- Comment on the issue to claim it, keep the PR to one issue, and link it with `Fixes #N`.
- See `CONTRIBUTING.md` for the PR flow.
