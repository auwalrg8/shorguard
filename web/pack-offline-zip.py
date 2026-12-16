#!/usr/bin/env python3
"""Pack the offline checker into a zip for serving it locally.

The zip holds exactly the files the hosted checker serves, plus a short note:
index.html, app.js, style.css, theme.js, pkg/shorguard_wasm.js and
pkg/shorguard_wasm_bg.wasm.

Usage: python3 web/pack-offline-zip.py SITE_DIR
Writes SITE_DIR/shorguard-offline-checker.zip
"""

import sys
import zipfile
from pathlib import Path

FILES = (
    "index.html",
    "app.js",
    "style.css",
    "theme.js",
    "pkg/shorguard_wasm.js",
    "pkg/shorguard_wasm_bg.wasm",
)

NOTE_NAME = "README.txt"
ZIP_NAME = "shorguard-offline-checker.zip"

NOTE = """Shorguard offline checker

This zip is the checker page, so you can run it on your own computer.

1. Unzip it.
2. In the unzipped folder, run:

   python3 -m http.server -d . 8000

3. Open http://localhost:8000

Do not open index.html directly from disk. Browsers will not load the
WebAssembly module from a file:// URL, so the folder has to be served over
http://localhost. Once the page has loaded, it works with the network off.
"""


def main() -> None:
    if len(sys.argv) != 2:
        raise SystemExit("usage: python3 web/pack-offline-zip.py SITE_DIR")
    site = Path(sys.argv[1])
    missing = [name for name in FILES if not (site / name).is_file()]
    if missing:
        raise SystemExit("missing checker files: " + ", ".join(missing))

    out = site / ZIP_NAME
    if out.exists():
        out.unlink()
    with zipfile.ZipFile(out, "w", compression=zipfile.ZIP_DEFLATED) as zf:
        for name in FILES:
            zf.write(site / name, name)
        zf.writestr(NOTE_NAME, NOTE)
    print(f"Wrote {out}")


if __name__ == "__main__":
    main()
