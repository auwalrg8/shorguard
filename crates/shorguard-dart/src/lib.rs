//! Dart / Flutter bindings for `shorguard`, for Sabi Wallet and other Flutter apps (SPEC.md
//! section 11, "FFI and bindings").
//!
//! The exposed surface is [`api::classify_json`] and [`api::core_version`], plain Rust
//! functions that take and return strings. `flutter_rust_bridge` 2.x generates the Dart bindings
//! from the [`api`] module; see `README.md` in this crate. The generated code is not checked in
//! yet.
#![forbid(unsafe_code)]

pub mod api;

pub use api::{classify_json, core_version};
