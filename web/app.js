// Shorguard offline checker. Loads the WebAssembly build from ./pkg (built by build.sh) and runs
// every classification locally. This file makes no network requests: the only load is the
// module's own .wasm file, from this folder.
import init, { classify_json, core_version, request_from_text } from "./pkg/shorguard_wasm.js";

const $ = (id) => document.getElementById(id);
const LEVELS = ["EXPOSED_AT_REST", "EXPOSED_ON_SPEND", "NOT_EXPOSED", "UNDETERMINED"];

// Public data: the genesis P2PKH address, and the genesis coinbase public key as evidence.
const EXAMPLE_INPUT = "# The genesis address. Open \"Evidence file\" to see what the key changes.\n" +
  "1A1zP1eP5QGefi2DMPTfTL5SLmv7DivfNa\n";
const EXAMPLE_EVIDENCE = JSON.stringify({
  description: "the genesis coinbase public key, published in block 0 (public data)",
  published_keys: [
    "04678afdb0fe5548271967f1a67130b7105cd6a828e03909a67962e0ea1f61deb649f6bc3f4cef38c4f35504e51ec112de5c384df7ba0b8d578a4c702b6bf11d5f",
  ],
}, null, 2);

let lastJson = null;

function showError(message) {
  $("result").hidden = true;
  $("error").hidden = false;
  $("error").textContent = String(message);
}

function buildRequest() {
  const text = $("input").value.trim();
  if (text.startsWith("{")) return text; // A JSON request, passed as is.
  const range = Number.parseInt($("range").value, 10);
  const request = JSON.parse(
    request_from_text(text, $("network").value, Number.isFinite(range) ? range : undefined),
  );
  const evidence = $("evidence").value.trim();
  if (evidence) {
    try {
      request.evidence = JSON.parse(evidence);
    } catch (e) {
      throw new Error(`evidence file: invalid JSON: ${e.message}`);
    }
  }
  return JSON.stringify(request);
}

function cell(text, className) {
  const td = document.createElement("td");
  td.textContent = text;
  if (className) td.className = className;
  return td;
}

function render(report) {
  // Summary per level. Built with textContent only: report strings are never parsed as HTML.
  const summary = $("summary");
  summary.replaceChildren();
  for (const level of LEVELS) {
    const box = document.createElement("div");
    box.className = `level ${level}`;
    const n = document.createElement("strong");
    n.textContent = report.summary.by_level[level].count;
    const name = document.createElement("span");
    name.textContent = level;
    box.append(n, name);
    summary.append(box);
  }

  const rows = $("outputs");
  rows.replaceChildren();
  report.outputs.forEach((o, i) => {
    const tr = document.createElement("tr");
    const where = o.address ??
      (o.outpoint ? `${o.outpoint.txid}:${o.outpoint.vout}` : o.script_pubkey);
    tr.append(
      cell(String(i + 1)),
      cell(where, "mono"),
      cell(o.output_type),
      cell(o.level, `tag ${o.level}`),
      cell(o.action_key),
      cell([...o.reasons, ...o.flags].join(", ")),
    );
    rows.append(tr);
  });

  for (const [id, items] of [["counted", report.counted], ["not-counted", report.not_counted]]) {
    const ul = $(id);
    ul.replaceChildren(...items.map((t) => {
      const li = document.createElement("li");
      li.textContent = t;
      return li;
    }));
  }
  $("disclaimer").textContent = report.disclaimer;
}

function check() {
  $("error").hidden = true;
  try {
    lastJson = classify_json(buildRequest());
    render(JSON.parse(lastJson));
    $("json").textContent = lastJson;
    $("result").hidden = false;
  } catch (e) {
    showError(e instanceof Error ? e.message : e);
  }
}

function download() {
  if (!lastJson) return;
  // A local blob download; nothing leaves the browser.
  const url = URL.createObjectURL(new Blob([lastJson], { type: "application/json" }));
  const a = document.createElement("a");
  a.href = url;
  a.download = "shorguard-report.json";
  a.click();
  URL.revokeObjectURL(url);
}

$("check").addEventListener("click", check);
$("download").addEventListener("click", download);
$("example").addEventListener("click", () => {
  $("input").value = EXAMPLE_INPUT;
  $("evidence").value = EXAMPLE_EVIDENCE;
  $("network").value = "bitcoin";
});

try {
  await init();
  $("version").textContent = `shorguard ${core_version()} (WebAssembly, offline)`;
  $("check").textContent = "Check";
  $("check").disabled = false;
} catch (e) {
  showError(`Could not load the WebAssembly module (${e.message ?? e}). Build it with ` +
    "web/build.sh and serve this folder over http://localhost; browsers do not load modules " +
    "from file:// URLs.");
}
