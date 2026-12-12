# Offline web checker

A static page that runs the shorguard core in the browser through WebAssembly
(`crates/shorguard-wasm`). Paste addresses, descriptors or extended public keys, raw transaction
hex, or a JSON request, and it shows the draft BIP-362 exposure level of each output and the JSON
report (`schema/report-0.1.0.json`).

## Offline

- All classification and descriptor derivation happen inside the WebAssembly module, in the tab.
- The page loads only its own files: `index.html`, `style.css`, `app.js` and `pkg/` (the module
  and its JavaScript glue). There are no fonts, analytics, CDNs or other hosts.
- The Content-Security-Policy in `index.html` enforces this: `default-src 'none'`, and scripts,
  styles and connections are limited to the page's own origin. `connect-src 'self'` exists only
  so the glue can load `pkg/shorguard_wasm_bg.wasm`.
- The Rust crate uses no browser API (no `web-sys` or `js-sys`), so it cannot make requests.
- "Save JSON" creates a local download from memory.

## Build and run

```sh
rustup target add wasm32-unknown-unknown
web/build.sh                          # writes web/pkg/ (git-ignored)
python3 -m http.server -d web 8000    # any static file server; bind to localhost
# open http://localhost:8000
```

`build.sh` uses `wasm-pack` when it is installed, otherwise `cargo build` plus `wasm-bindgen`
(install `wasm-bindgen-cli` at the version of `wasm-bindgen` in `Cargo.lock`). The core depends
on `secp256k1-sys`, which compiles C, so a clang that can target `wasm32` must be available
(set `CC_wasm32_unknown_unknown` if the `clang` on `PATH` cannot).

Browsers do not load ES modules or `.wasm` files from `file://` URLs, so the folder has to be
served over `http://localhost`. Once loaded, the page works with the network disconnected.

## Input

- Lines: one address, descriptor, extended public key (xpub/ypub/zpub, tpub/upub/vpub) or raw
  transaction hex per line; blank lines and `#` comments are ignored. Network and descriptor
  range come from the controls. An optional evidence file can be pasted under "Evidence file".
- JSON: a `ReportRequest` object (starts with `{`), as accepted by `shorguard check --file`.
  It carries its own network, range and evidence.

Private keys are refused by the core, and error messages name the line, never its content.
Never paste seed words or private keys anyway.

## JavaScript API

The module exports three functions (see `crates/shorguard-wasm/src/lib.rs`). Errors are thrown
as strings.

```js
import init, { classify_json, core_version, request_from_text } from "./pkg/shorguard_wasm.js";
await init();
const request = request_from_text("1A1zP1eP5QGefi2DMPTfTL5SLmv7DivfNa", "bitcoin", 20);
const report = JSON.parse(classify_json(request));
```
