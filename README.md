# Pillarbox

> Protobuf messaging for Rust: a transactional outbox on Postgres, with delivery over NATS JetStream.

**Status: early development.** There is no public API or release yet. Follow the
[issues](https://github.com/WeekTwenty/Pillarbox/issues) for progress.

## What it is for

A service that saves data and then publishes an event can fail between the two, and the event
is lost. Pillarbox saves the event in the same Postgres transaction as the data, then sends it
to JetStream and keeps it until JetStream confirms it.

Version 0.1.0 is planned to have:

- **An outbox**, written in your own `sqlx` transaction
- **A relay** that publishes saved events, and catches up after an outage
- **A consumer** with explicit acknowledgement, retries and a dead-letter stream
- **An inbox**, so that an event delivered twice takes effect once

Payloads are protobuf only. Delivery is at least once, and the order of events isn't guaranteed.

## Installing

Releases will be published to Artificer Vault, not crates.io. Instructions will be added with
version 0.1.0.

## Contributing

You need [rustup](https://rustup.rs), which installs the right Rust version by itself.

```bash
cargo fmt --all --check
cargo clippy --all-targets --all-features --locked -- -D warnings
cargo test --all-features --locked
cargo deny check     # needs `cargo install cargo-deny`
```

## License

Apache-2.0
