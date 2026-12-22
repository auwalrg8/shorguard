//! Dart / Flutter bindings for `shorguard`, for Sabi Wallet and other Flutter apps (SPEC.md
//! section 11, "FFI and bindings").
//!
//! The exposed surface is [`api::classify_json`], [`api::display_json`] and
//! [`api::core_version`], plain Rust
//! functions that take and return strings. `flutter_rust_bridge` 2.13.0 generates the bridge
//! from the [`api`] module: `src/frb_generated.rs` here and the Dart package in `dart/` at the
//! repository root. Regenerate both with `flutter_rust_bridge_codegen generate` in `dart/`.
//!
//! `unsafe` is denied for the crate and forbidden in [`api`]. The one exception is the generated
//! FFI module: flutter_rust_bridge's glue needs `unsafe` blocks and `#[no_mangle]` exports, so
//! `forbid` cannot be used at the crate root.
#![deny(unsafe_code)]

pub mod api;
#[allow(unsafe_code)]
mod frb_generated;

pub use api::{classify_json, core_version, display_json};
