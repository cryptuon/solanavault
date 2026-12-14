# Contributing

Thanks for your interest in contributing. This project is part of an active development portfolio; APIs and behavior may change between releases. Issues and PRs are welcome.

## Reporting issues

When opening an issue, please include:

- The version (or commit) you're on
- Your platform / language runtime version
- A minimal reproduction
- What you expected vs. what happened

If you have a fix or workaround, mention it — even partial information helps.

## Pull requests

1. **Fork** the repository and create a feature branch from `main`.
2. **Make focused changes**: keep each PR scoped to one logical change.
3. **Add tests** for new behavior or bug fixes when there's a reasonable place to put them.
4. **Run existing tests** locally and ensure they pass (`cargo test --workspace` on Rust 1.95.0; see `AGENTS.md`).
5. **Write a clear commit message** that explains *why* the change is needed, not just *what* changed.
6. **Open a PR** with a description that covers motivation, approach, and any tradeoffs.

Smaller, well-described PRs are merged faster than large multi-purpose ones.

## Code style

- Match the existing style in the file you're editing.
- If the repo has a formatter or linter configured (`rustfmt`, `black`, `prettier`, etc.), run it before pushing.
- Add type annotations where the language supports them.
- Avoid drive-by reformatting unrelated code in the same PR.

## Tests

- Add tests for new behavior when there's a reasonable place to put them.
- Update tests that the change breaks rather than deleting them; if behavior is genuinely deprecated, document why in the PR.

## Documentation

- Update the README or docs site (`documentation/`) when public behavior changes.
- New features that are reachable from the public API need at least a one-paragraph note.

## Areas that need help

- Documentation polish and missing examples
- Test coverage on edge cases
- Platform-specific bug reports
- Real-world usage notes

## Code of conduct

This project follows the [Cryptuon code of conduct](https://github.com/cryptuon/.github/blob/main/CODE_OF_CONDUCT.md).

## Pick an issue

- All open work is on the public roadmap board: https://github.com/orgs/cryptuon/projects/1
- `good first issue` marks small, self-contained items; `help wanted` marks work the maintainers would welcome; `agent-ready` marks issues that name the files involved and have "Done when" criteria, suitable for a coding agent.
- Comment on an issue to claim it before you start, keep each PR to one issue, and link it with `Fixes #N`.
- `AGENTS.md` lists the exact build and test commands CI runs (Rust 1.95.0, `cargo test --workspace`) and the project layout.
- Read the [project status](README.md#project-status) table first: much of the network and on-chain code is a prototype.
- Organisation-wide guidelines: https://github.com/cryptuon/.github/blob/main/CONTRIBUTING.md

## Questions

Ask in [Discussions Q&A](https://github.com/cryptuon/solanavault/discussions/categories/q-a) if you're unsure about:

- Whether a contribution is in scope
- How to set up the development environment
- Architecture or design decisions
- Whether a feature is planned

Open design questions are discussed as RFCs in [Ideas](https://github.com/cryptuon/solanavault/discussions/categories/ideas).

Reaching the maintainers privately: **contact@cryptuon.com**. Security issues: see [SECURITY.md](SECURITY.md).
