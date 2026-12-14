# CLAUDE.md

Instructions for Claude Code live in [`AGENTS.md`](AGENTS.md). It has the exact commands CI runs, the layout, conventions and the files not to touch. Read it first.

Claude-specific notes:

- Check the [project status](README.md#project-status) table before describing any subsystem as working. Most of the network, consensus, payment and on-chain code is a prototype.
- Use Rust 1.95.0 (`rustup override set 1.95.0`). Newer compilers fail on the Solana 1.18 crates.
- The workspace build is large. If disk is tight, build with `CARGO_PROFILE_DEV_DEBUG=0`.
- Never deploy the Anchor programs to mainnet or use a real wallet keypair.
