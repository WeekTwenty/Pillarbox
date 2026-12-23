//! Protobuf messaging for Rust services, with a transactional outbox on Postgres and
//! delivery over NATS `JetStream`.
//!
//! Pillarbox is for a service that changes its own data and has to tell others about it. The
//! event is saved in the same database transaction as the change, so one never exists without
//! the other. It is then sent to `JetStream`, and kept until `JetStream` confirms it.
//!
//! Delivery is at least once, so an event can arrive more than once. Pillarbox will include an
//! inbox that lets a consumer apply each event's effect once.
//!
//! # Status
//!
//! This crate is a scaffold. The envelope, outbox, relay and consumer are not built yet, and
//! there is no public API.
