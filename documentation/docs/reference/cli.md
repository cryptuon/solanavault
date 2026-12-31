# CLI Commands

SolanaVault ships four workspace binaries: `vault-cli`, `vault-node`,
`vault-rpc-proxy`, and `vault-rpc-decentralized`. The examples below use Cargo
from the repository root with Rust 1.95.0. They can also be run using the
corresponding binary under `target/debug/` after building it.

This is a research prototype. Local storage and the lossless compression
adapter work, but the distributed network, staking, payments and light client
are scaffolding. The RPC proxies return synthetic block data today
([#6](https://github.com/cryptuon/solanavault/issues/6)).

## vault-cli

View available subcommands:

```bash
cargo +1.95.0 run -p vault-cli -- --help
```

### compress-demo

Compresses generated zero bytes with `ProductionCompressor` (the lossless zstd
block preset). It does not fetch the requested Solana slots, and is not a real
archival workflow.
The demo allocates 100 MiB of synthetic data regardless of the chosen range
and can be slow in a debug build.

| Option | Meaning |
|--------|---------|
| `--blocks <BLOCKS>` | Required block range, in `start:end` format |
| `--output <OUTPUT>` | Output file; defaults to `compressed_blocks.vault` |

```bash
cargo +1.95.0 run -p vault-cli -- compress-demo --help
```

### deploy-to-vault

Reads an existing compressed file and simulates storage allocation across
three local in-memory nodes. It does not deploy data to a live network.

| Option | Meaning |
|--------|---------|
| `--compressed-blocks <COMPRESSED_BLOCKS>` | Required path to the compressed file |

For example, after running the local node demonstration below, use one of the
local compressed block files:

```bash
cargo +1.95.0 run -p vault-cli -- deploy-to-vault --compressed-blocks ./vault-demo-data/blocks/block_244000000.vault
```

### cost-analysis

Prints a simulated storage-cost comparison to the terminal. Its cost and
latency figures are assumptions, not measurements of actual network performance
or current pricing.

| Option | Meaning |
|--------|---------|
| `--blocks <BLOCKS>` | Number of blocks to analyze (integer); defaults to `1000` |
| `--bigquery-cost-per-tb <BIGQUERY_COST_PER_TB>` | Assumed BigQuery cost per TB; defaults to `5.0` |

```bash
cargo +1.95.0 run -p vault-cli -- cost-analysis --blocks 100 --bigquery-cost-per-tb 5.0
```

### import-car

Streams a rooted Old Faithful CARv1 archive from a local file or HTTP(S) URL
into local block storage. Supply an actual archive when invoking this command.

| Option | Meaning |
|--------|---------|
| `--car <CAR>` | Required path or HTTP(S) URL |
| `--data-dir <DATA_DIR>` | Required destination directory |
| `--from-slot <FROM_SLOT>` | Optional first slot, inclusive; defaults to no lower filter |
| `--to-slot <TO_SLOT>` | Optional last slot, inclusive; defaults to no upper filter |
| `--previous-blockhash <PREVIOUS_BLOCKHASH>` | Optional parent hash for the first block if not stored locally |

```bash
cargo +1.95.0 run -p vault-cli -- import-car --help
```

### Other subcommands

`store`, `retrieve` and `status` are currently placeholders: they print that
the command is not implemented. Clap also provides `help` and `--help` for
subcommands, and `-V/--version` for the CLI itself.

## vault-node

The storage node takes options directly, not subcommands.

```bash
cargo +1.95.0 run -p vault-node -- --help
```

| Option | Meaning | Default |
|--------|---------|---------|
| `--node-id <NODE_ID>` | Node identifier | `node-1` |
| `--bind-address <BIND_ADDRESS>` | Socket address passed to the storage node | `127.0.0.1:8080` |
| `--data-dir <DATA_DIR>` | Compressed block storage directory | `./vault-data` |
| `--capacity <CAPACITY>` | Capacity in bytes (unsigned integer) | `107374182400` (100 GiB) |
| `--debug` | Enable debug logging | Off |
| `--bootstrap-nodes <BOOTSTRAP_NODES>` | Comma-separated bootstrap addresses | Empty |
| `--min-stake <MIN_STAKE>` | Configured minimum stake (unsigned integer); not enforced in the prototype | `1000000000` |
| `--tui` | Terminal UI; requires the `tui` feature | Off |
| `--dashboard-port <DASHBOARD_PORT>` | Enable the web dashboard on this port; requires the `dashboard` feature | Unset |
| `-h, --help` | Show help | |
| `-V, --version` | Show version | |

Example local node demonstration (use Ctrl+C to stop):

```bash
cargo +1.95.0 run -p vault-node -- --node-id demo-node --data-dir ./vault-demo-data
```

The bootstrap addresses are accepted and displayed, but this does not
establish a working P2P network. There is no TOML configuration-file flag.

### Optional interfaces

The `tui` and `dashboard` features are off by default; `full` enables both.
The web dashboard build requires the frontend assets under
`crates/vault-node/dashboard-frontend/dist`. Build them first with Node.js
and npm:

```bash
(cd crates/vault-node/dashboard-frontend && npm install && npm run build)
```

Inspect the feature-specific arguments using:

```bash
cargo +1.95.0 run -p vault-node --features tui -- --help
cargo +1.95.0 run -p vault-node --features dashboard -- --help
```

With the respective feature enabled, supply `--tui` for terminal mode or
`--dashboard-port <PORT>` for the web UI.

## vault-rpc-proxy

The centralized prototype RPC proxy starts directly on
`http://127.0.0.1:3030`. No command-line argument parser is implemented:
passing `--help` also starts the server. Its upstream URL is read from the
`SOLANA_RPC_URL` environment variable (default:
`https://api.mainnet-beta.solana.com`), but serving real upstream block data
is not implemented yet.

```bash
cargo +1.95.0 run -p vault-rpc-proxy --bin vault-rpc-proxy
```

Stop with Ctrl+C before starting the other proxy.

## vault-rpc-decentralized

This is the other binary in the `vault-rpc-proxy` package. It initializes the
prototype decentralized node before binding the HTTP server at
`http://127.0.0.1:3030`. It uses the fixed local node address
`127.0.0.1:4040` and attempts to connect to bootstrap addresses on ports
4041, 4042 and 4043. Startup can wait for those peers, so a single instance
may not reach the HTTP listener. It does not accept command-line arguments
or implement a help parser. Peer discovery and consensus are not production-ready.

```bash
cargo +1.95.0 run -p vault-rpc-proxy --bin vault-rpc-decentralized
```

Both proxies use the same HTTP port, so run them separately.

## Next Steps

- [Configuration Reference](configuration.md) - Configuration options
- [API Reference](api.md) - API documentation
- [Quick Start](../guides/quickstart.md) - Get started guide
