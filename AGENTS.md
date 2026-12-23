# AGENTS.md: Pillarbox

Rules for AI agents working in this repo. They add to the org-wide rules in the WeekTwenty
workspace `AGENTS.md`, and win where the two conflict.

## What this is

A library for sending protobuf events between Rust services: a transactional outbox on Postgres,
a relay to NATS JetStream, and a consumer with an inbox. The first user is another WeekTwenty
product, but any Rust service should be able to use it.

## Layout

- `src/lib.rs`: the crate root (`pillarbox`)
- Unit tests sit next to the code they test, in `#[cfg(test)] mod tests` modules
- `tests/`: integration tests against the public API, using real Postgres and NATS in containers

## Commands

```bash
cargo fmt --all
cargo clippy --all-targets --all-features --locked -- -D warnings
cargo test --all-features --locked
cargo deny check     # needs `cargo install cargo-deny`
```

## Releasing

Pushing a `vX.Y.Z` tag runs `.github/workflows/release.yml`, which publishes the crate to Artificer
Vault. The tag must match `version` in `Cargo.toml`, and a full release must be on `main`. A
published version can't be replaced. **Never push a tag unless a human asks for that release.**

## Rules specific to this repo

- **No domain code.** No types, names or rules from any product that uses this crate. Test: could
  an unrelated app use it unchanged?
- **This repo is public.** Don't mention private products or customers in code, docs, commits or
  issues.
- **Protobuf only.** No JSON payloads and no brokers other than JetStream.
- **Never log a payload** or put its content in an error.
- The outbox writes in the caller's transaction. It never opens or commits one itself.
- Mark an outbox row as published only after JetStream acknowledges it.
- Add a dependency when the code first needs it. These versions compiled together on Rust 1.100.1:
  `async-nats` 0.53.0, `sqlx` 0.9.1 and `prost` 0.14.6.
- Use the `ring` TLS provider for both `async-nats` and `sqlx`, so that only one is linked.
- CI is written out in this repo. A public repo can't call the shared workflow in the private
  workspace repo, so copy changes across by hand.
