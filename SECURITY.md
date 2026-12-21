# Security Policy

## Reporting a vulnerability

SolanaVault is pre-launch. Security findings are tracked in **public issues** on purpose, so that fixes and discussion stay visible.

1. **Default:** open an issue with the `security` label: https://github.com/cryptuon/solanavault/issues/new
2. **If a finding must stay private** (for example, it affects a deployment someone else runs), use **[Report a vulnerability](https://github.com/cryptuon/solanavault/security/advisories/new)** instead, or email **contact@cryptuon.com** with the subject line `SECURITY: solanavault`.

Expect an initial acknowledgement within a few working days.

When reporting, please include:

- A description of the vulnerability and its potential impact
- Steps to reproduce, or a proof-of-concept where possible
- The affected component (crate, binary or Anchor program) and commit
- Any mitigations or workarounds you've identified

## Current state

SolanaVault is a prototype and nothing is deployed to mainnet. Known weaknesses are tracked in public issues, so you don't need to report them again:

- Anchor program account-validation and PDA bugs (#4)
- Consensus signatures that are not real signatures (#5)
- Gateway payment validation that trusts the client (#11)

Please report anything new as described above, especially in `programs/` or in code that handles keys, signatures or payments.

## Coordinated disclosure

We'll work with you to understand the issue, assess severity, and prepare a fix. We ask that you:

- If you reported privately, give a reasonable window for a fix to land before disclosing it publicly
- Avoid testing against shared infrastructure, public RPC endpoints, third-party services, or other users' data
- Never use mainnet funds or real wallets to demonstrate an issue; use localnet or devnet

Once a fix is shipped, we're happy to credit the reporter in the advisory unless they prefer to remain anonymous.

## Scope

This policy covers the source code in this repository, including `programs/`. It does not cover third-party dependencies (please report those upstream first, for example to Agave, Anchor or the `nng` crate).

## Supported versions

Only `main` is supported. There are no releases yet.

## Bounty

We don't operate a bug bounty program. Valid findings are credited.
