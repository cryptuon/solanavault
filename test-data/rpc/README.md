# RPC conformance fixtures

Captured on 2026-12-23 UTC from https://api.mainnet-beta.solana.com for
mainnet slots 484988600 through 484988604 and the first transaction in each.
Their block times fall after [Alpenglow activation](https://solana.com/upgrades/alpenglow)
on 2026-10-21.
Each gzip file contains the complete JSON-RPC response. To refresh from the
repository root with Python 3 and curl, run `python3 test-data/rpc/capture.py`.
This manual step requires network access. Tests only read the checked-in files.

Requests use ID 1, the default finalized commitment and
`maxSupportedTransactionVersion: 1` because the sample includes v1 transactions.
Block requests specify `transactionDetails: "full"`. The capture script records
the exact curl invocation and derives each signature from the JSON block.

| Method | json | base64 |
| --- | --- | --- |
| getBlock | Fails (synthetic block) | Fails (synthetic block) |
| getTransaction | Fails (placeholder) | Fails (placeholder) |

Other encodings and the decentralized binary are untested.

Run `cargo test -p vault-rpc-proxy --test conformance` to check that the
captures agree across methods and encodings and that the proxy handles a slot
above its simulated tip without panicking. Append `-- --ignored` to run
the four pending proxy comparisons. Remove their ignore attributes when
[#6](https://github.com/cryptuon/solanavault/issues/6) lands.

Each comparison seeds the proxy's in-memory compression workflow with the
JSON block result and calls its POST /rpc route through Warp without sockets.
The proxy currently has no storage directory option. Compare the entire
JSON-RPC envelope by JSON value, ignoring no fields. Object key order and
whitespace are immaterial. After [#9](https://github.com/cryptuon/solanavault/issues/9),
use Agave's transaction-status types for server-side encoding and keep the
captured responses as independent expectations.
