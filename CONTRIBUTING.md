# Contributing

Thanks for helping improve Min3craft-s3rver.

## Before changing protocol code

1. Read [docs/AUDIT.md](docs/AUDIT.md) and [docs/PROTOCOL.md](docs/PROTOCOL.md).
2. Use the pinned Minecraft 26.3 data source and extraction commit recorded in those documents. Do not copy packet IDs, field order, registry values, or NBT layouts from another release.
3. Add a source/version comment for every implemented packet layout.
4. Include malformed-input, boundary, and state-transition tests. Prefer raw-TCP integration tests for transport behavior.
5. Preserve the existing status path and experimental world/storage tools unless a change is justified and tested.

## Required local checks

```sh
cargo fmt --all -- --check
cargo check --all-targets
cargo clippy --all-targets -- -D warnings
cargo test --all-targets
cargo build --release
```

Run `cargo audit` when cargo-audit is installed and report if it is unavailable. Do not claim a check passed unless its output or CI result is available.

## Security and data handling

- Never commit credentials, access tokens, private keys, player data, or real world saves.
- Do not test against servers or accounts without authorization.
- Do not add unbounded allocations, panic paths for hostile input, insecure crypto, or silent authentication fallbacks.
- Do not describe custom prototype storage as Minecraft Anvil storage.
- Do not publish a release or mark a stage complete without the corresponding tests and acceptance evidence.

## Pull requests

Keep changes small and reviewable. Explain the protocol source, behavior, tests, compatibility impact, and remaining limitations. Do not force-push shared branches or merge draft PR #1 without explicit approval.
