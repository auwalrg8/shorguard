#!/bin/sh
# Build the WebAssembly module for the offline checker into web/pkg/.
#
# Needs: the wasm32-unknown-unknown target (rustup target add wasm32-unknown-unknown), a clang
# that can target wasm32 (secp256k1-sys compiles C; set CC_wasm32_unknown_unknown to point at
# one if `clang` on PATH cannot), and either wasm-pack or wasm-bindgen-cli at the same version
# as the wasm-bindgen crate in Cargo.lock.
set -eu
cd "$(dirname "$0")/.."

if command -v wasm-pack >/dev/null 2>&1; then
  wasm-pack build crates/shorguard-wasm --release --target web --out-dir ../../web/pkg --no-pack
else
  cargo build --release --locked --target wasm32-unknown-unknown -p shorguard-wasm
  wasm-bindgen --target web --out-dir web/pkg \
    target/wasm32-unknown-unknown/release/shorguard_wasm.wasm
fi
python3 web/pack-offline-zip.py web
echo "Built web/pkg and web/shorguard-offline-checker.zip. Serve web/ locally, for example: python3 -m http.server -d web 8000"
