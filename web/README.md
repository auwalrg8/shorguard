# Offline web checker

A static page that runs the shorguard core in the browser through WebAssembly
(`crates/shorguard-wasm`). Paste addresses, descriptors or extended public keys, raw transaction
hex, or a JSON request, and it shows the draft BIP-362 exposure level of each output and the JSON
report (`schema/report-0.1.0.json`).

Hosted copy: <https://auwalrg8.github.io/shorguard/>. `.github/workflows/pages.yml` builds the module and deploys
`index.html`, `app.js`, `style.css`, `theme.js` and `pkg/` on each push to `main` that changes the
page or the crates it uses. The same build also puts `shorguard-offline-checker.zip` on the site:
those files, plus a short note. The page footer links to it as a download for running the checker
locally. The host sees the visitor's IP address when the page is downloaded,
like any website; what you paste or open stays in the tab. For no host at all, build and serve it
locally as below.

## Offline

- All classification and descriptor derivation happen inside the WebAssembly module, in the tab.
- The page loads only its own files: `index.html`, `style.css`, `theme.js`, `app.js` and `pkg/`
  (the module and its JavaScript glue). There are no fonts, images, analytics, CDNs or other
  hosts: icons and the illustration are inline SVG.
- The Content-Security-Policy in `index.html` enforces this: `default-src 'none'`, and scripts,
  styles and connections are limited to the page's own origin. `connect-src 'self'` exists only
  so the glue can load `pkg/shorguard_wasm_bg.wasm`.
- The Rust crate uses no browser API (no `web-sys` or `js-sys`), so it cannot make requests.
- "Save .json" creates a local download from memory; "Open file" and drag-and-drop read files
  in the browser and never upload them.
- The header shows how many requests the page has made since it finished loading, counted by
  the browser (`PerformanceObserver`). Checking never adds any.
- The only thing stored is the theme choice (System, Light or Dark), in this browser's
  `localStorage`. Inputs and reports are never stored.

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

You can also download the zip from the hosted page, unzip it, and serve that folder:

```sh
python3 -m http.server -d . 8000
# open http://localhost:8000
```

## Input

- Lines: one address, descriptor, extended public key (xpub/ypub/zpub, tpub/upub/vpub) or raw
  transaction hex per line; blank lines and `#` comments are ignored. Network and descriptor
  range come from the controls. An optional evidence file can be pasted under "Evidence file".
- JSON: a `ReportRequest` object (starts with `{`), as accepted by `shorguard check --file`.
  It carries its own network, range and evidence.

While you type, each line gets a chip saying what it was recognised as (address, xpub,
descriptor, raw tx, JSON request) or what is wrong with it, before you press Check. Samples,
"Open file", drag-and-drop and <kbd>Ctrl</kbd>/<kbd>⌘</kbd> + <kbd>Enter</kbd> are available.

Private keys are refused by the core, and error messages name the line, never its content.
Never paste seed words or private keys anyway.

## Results

- A count of outputs, a bar showing each level's share, and four level tiles. Selecting a tile
  or a bar segment filters the list; a search box filters by address, script or type.
- Each output opens to the reason in plain words, the action for its level, its address,
  `scriptPubKey` and outpoint (with copy buttons), and the raw reason codes.
- What was and was not counted, and the JSON report (copy or save).
- The theme follows the system setting; the header button switches System → Light → Dark.
  Levels always carry an icon and a label, never colour alone, and animation is off when the
  system asks for reduced motion.

## JavaScript API

The module exports four functions (see `crates/shorguard-wasm/src/lib.rs`). Errors are thrown
as strings.

```js
import init, { classify_json, core_version, display_json, request_from_text } from "./pkg/shorguard_wasm.js";
await init();
const request = request_from_text("1A1zP1eP5QGefi2DMPTfTL5SLmv7DivfNa", "bitcoin", 20);
const report = JSON.parse(classify_json(request));
// Optional wallet-UX labels (Bitcoin Design guide), one per report output, same order.
const display = JSON.parse(display_json(request));
```
