// Shorguard offline checker. Loads the WebAssembly build from ./pkg (built by build.sh) and runs
// every classification locally. This file makes no network requests: the only load is the
// module's own .wasm file, from this folder. Report strings are always inserted as text, never
// parsed as HTML.
import init, { classify_json, core_version, display_json, request_from_text } from "./pkg/shorguard_wasm.js";

const $ = (id) => document.getElementById(id);

// ---------- Static content ----------

const LEVELS = [
  {
    code: "EXPOSED_AT_REST", cls: "lv-rest", icon: "i-unlock", name: "Exposed at rest",
    meaning: "The public key is already public on-chain, whether or not the coins move.",
    action: "Migrate: move funds to an output type that is not exposed at rest once one you trust exists. Until then, do not add funds.",
  },
  {
    code: "EXPOSED_ON_SPEND", cls: "lv-spend", icon: "i-clock", name: "Exposed on spend",
    meaning: "The key is hidden behind a hash until the output is spent; spending reveals it while the transaction is unconfirmed.",
    action: "Sweep when spending: stop reusing the address, and spend every output paying it in one transaction.",
  },
  {
    code: "NOT_EXPOSED", cls: "lv-not", icon: "i-shield", name: "Not exposed",
    meaning: "Every spending path would need a post-quantum signature. The draft says no deployed output type qualifies today.",
    action: "No action.",
  },
  {
    code: "UNDETERMINED", cls: "lv-undet", icon: "i-help", name: "Undetermined",
    meaning: "The data supplied cannot rule out that the key was published. Shorguard never guesses a better level.",
    action: "Treat like migrate (the draft's fail-closed rule). Supplying raw transactions or evidence can settle it.",
  },
];
const LEVEL_BY_CODE = Object.fromEntries(LEVELS.map((l) => [l.code, l]));

// Optional wallet-UX labels (Bitcoin Design guide, "Quantum-ready wallet", "Show exposure per
// coin"). Shown next to the BIP-362 level, never instead of it: they are not BIP-362 levels and
// not a risk score. Label and note text come from the engine's display_json.
const UX = {
  NEEDS_ATTENTION: { cls: "ux-attn", icon: "i-alert" },
  INFORMATIONAL: { cls: "ux-info", icon: null },
  NONE: { cls: "ux-none", icon: null },
  UNDETERMINED: { cls: "ux-undet", icon: "i-help" },
};
const UX_ORDER = ["NEEDS_ATTENTION", "INFORMATIONAL", "NONE", "UNDETERMINED"];

const ACTIONS = { MIGRATE: "Migrate", SWEEP_WHEN_SPENDING: "Sweep when spending", NONE: "None" };

const REASONS = {
  structural_public_key: "The public key is written in the output script itself (P2PK, bare multisig or Taproot), so it was public from the moment the output confirmed.",
  own_spend: "A confirmed spend of this exact script published its key or revealed its script.",
  derived_disclosure: "A public key, script or leaf published elsewhere in the data you supplied matches this output's hash.",
  aggregate_spend_count: "Outputs paying this same script have been spent, which revealed the key.",
  incomplete_history: "The key sits behind a hash, and the history checked is incomplete, so an earlier reveal cannot be ruled out.",
  unrecognized_type: "Shorguard does not recognise this output type.",
  published_key_index: "The key was found in an index of published keys.",
  invalid_public_key: "The script carries keys that are not valid points, so the structural rule cannot be applied.",
  complete_history_not_disclosed: "The complete confirmed history shows no reveal. The key will be revealed when the output is spent.",
};
const FLAGS = {
  p2mr_pre_activation: "P2MR is not active on this network yet (BIP 360); the result assumes current rules.",
};

// Public data only: the genesis block and BIP 32 test vector 1.
const GENESIS_ADDR = "1A1zP1eP5QGefi2DMPTfTL5SLmv7DivfNa";
const GENESIS_PUBHEX = "04678afdb0fe5548271967f1a67130b7105cd6a828e03909a67962e0ea1f61deb649f6bc3f4cef38c4f35504e51ec112de5c384df7ba0b8d578a4c702b6bf11d5f";
const GENESIS_TX = "01000000010000000000000000000000000000000000000000000000000000000000000000ffffffff4d04ffff001d0104455468652054696d65732030332f4a616e2f32303039204368616e63656c6c6f72206f6e206272696e6b206f66207365636f6e64206261696c6f757420666f722062616e6b73ffffffff0100f2052a01000000434104678afdb0fe5548271967f1a67130b7105cd6a828e03909a67962e0ea1f61deb649f6bc3f4cef38c4f35504e51ec112de5c384df7ba0b8d578a4c702b6bf11d5fac00000000";
const XPUB = "xpub661MyMwAqRbcFtXgS5sYJABqqG9YLmC4Q1Rdap9gSE8NqtwybGhePY2gZ29ESFjqJoCu1Rupje8YtGqsefD265TMg7usUDFdp6W1EGMcet8";
const SAMPLES = {
  address: { input: `# The genesis address\n${GENESIS_ADDR}\n`, evidence: "" },
  evidence: {
    input: `# The genesis address, with its public key as evidence\n${GENESIS_ADDR}\n`,
    evidence: JSON.stringify({ description: "the genesis coinbase public key, published in block 0", published_keys: [GENESIS_PUBHEX] }, null, 2),
  },
  xpub: { input: `# BIP 32 test vector 1 (public). Derived here, never sent.\n${XPUB}\n`, evidence: "", range: 5 },
  tx: { input: `# The genesis coinbase transaction\n${GENESIS_TX}\n`, evidence: "" },
  json: {
    input: JSON.stringify({ network: "bitcoin", addresses: [GENESIS_ADDR], raw_txs: [GENESIS_TX] }, null, 2),
    evidence: "",
  },
};

// ---------- Small DOM helpers ----------

/** Create an element. Attributes are set one by one; children are nodes or text. */
function h(tag, attrs = {}, ...children) {
  const el = document.createElement(tag);
  for (const [k, v] of Object.entries(attrs)) {
    if (v === false || v == null) continue;
    if (k === "class") el.className = v;
    else if (k.startsWith("on")) el.addEventListener(k.slice(2), v);
    else el.setAttribute(k, v === true ? "" : v);
  }
  for (const c of children.flat()) {
    if (c == null || c === false) continue;
    el.append(c instanceof Node ? c : document.createTextNode(String(c)));
  }
  return el;
}
const SVG_NS = "http://www.w3.org/2000/svg";
function icon(id, cls = "ico") {
  const svg = document.createElementNS(SVG_NS, "svg");
  svg.setAttribute("class", cls);
  svg.setAttribute("aria-hidden", "true");
  const use = document.createElementNS(SVG_NS, "use");
  use.setAttribute("href", `#${id}`);
  svg.append(use);
  return svg;
}
function shortMid(s, head = 12, tail = 10) {
  return s.length > head + tail + 3 ? `${s.slice(0, head)}…${s.slice(-tail)}` : s;
}
function plural(n, one, many = `${one}s`) { return `${n} ${n === 1 ? one : many}`; }

let toastTimer;
function toast(message) {
  const t = $("toast");
  t.textContent = message;
  t.classList.add("show");
  clearTimeout(toastTimer);
  toastTimer = setTimeout(() => t.classList.remove("show"), 1800);
}

async function copy(text, what = "Copied") {
  try {
    await navigator.clipboard.writeText(text);
  } catch (_) {
    const ta = h("textarea", { class: "visually-hidden" }, text);
    document.body.append(ta);
    ta.select();
    document.execCommand("copy");
    ta.remove();
  }
  toast(what);
}

// ---------- Theme (system by default; System → Light → Dark) ----------

const THEMES = [
  { value: "system", icon: "i-auto", label: "system" },
  { value: "light", icon: "i-sun", label: "light" },
  { value: "dark", icon: "i-moon", label: "dark" },
];
function currentTheme() { return document.documentElement.dataset.theme || "system"; }
function applyThemeButton() {
  const t = THEMES.find((x) => x.value === currentTheme());
  const btn = $("theme");
  btn.replaceChildren(icon(t.icon));
  btn.setAttribute("aria-label", `Theme: ${t.label}. Change theme`);
  btn.title = `Theme: ${t.label}`;
}
$("theme").addEventListener("click", () => {
  const i = THEMES.findIndex((x) => x.value === currentTheme());
  const next = THEMES[(i + 1) % THEMES.length].value;
  if (next === "system") delete document.documentElement.dataset.theme;
  else document.documentElement.dataset.theme = next;
  try {
    if (next === "system") localStorage.removeItem("shorguard-theme");
    else localStorage.setItem("shorguard-theme", next);
  } catch (_) { /* storage blocked: the choice lasts for this page only */ }
  applyThemeButton();
  toast(`Theme: ${next}`);
});
applyThemeButton();

// ---------- Offline counter: requests made after the page finished loading ----------

let requestsSinceLoad = 0;
function updateOffline() {
  const long = requestsSinceLoad === 0
    ? "Offline · 0 requests since load"
    : `${plural(requestsSinceLoad, "request")} since load`;
  const short = requestsSinceLoad === 0 ? "Offline · 0 sent" : `${requestsSinceLoad} sent`;
  $("offline-text").replaceChildren(h("span", { class: "long" }, long), h("span", { class: "short" }, short));
  $("offline").classList.toggle("warn", requestsSinceLoad > 0);
}
function startRequestCounter() {
  if (!("PerformanceObserver" in window)) return;
  const seen = new Set(performance.getEntriesByType("resource").map((e) => e.name + e.startTime));
  new PerformanceObserver((list) => {
    for (const e of list.getEntries()) {
      if (!seen.has(e.name + e.startTime)) requestsSinceLoad += 1;
    }
    updateOffline();
  }).observe({ type: "resource" });
  updateOffline();
}

// ---------- Level guide ----------

$("guide").replaceChildren(...LEVELS.map((l) => h("article", { class: `gcard ${l.cls}` },
  icon(l.icon),
  h("h3", {}, l.name),
  h("code", {}, l.code),
  h("p", {}, l.meaning),
  h("p", { class: "act" }, l.action),
)));

// ---------- Live input detection ----------

let engineReady = false;

function descriptorCount(line, range) {
  if (!line.includes("(") || line.includes("<0;1>")) return 2 * range;
  return line.includes("*") ? range : 1;
}

function detect(text) {
  const trimmed = text.trim();
  if (!trimmed) return { items: [], ok: 0, bad: 0 };
  const network = $("network").value;
  const range = Number.parseInt($("range").value, 10) || 20;
  const items = [];
  if (trimmed.startsWith("{")) {
    try {
      const o = JSON.parse(trimmed);
      const n = (o.addresses?.length ?? 0) + (o.descriptors?.length ?? 0) + (o.raw_txs?.length ?? 0);
      items.push({ ok: true, label: "JSON request", detail: `${plural(n, "input")}${o.evidence ? " + evidence" : ""}` });
    } catch (e) {
      items.push({ ok: false, label: "JSON", detail: `not valid JSON yet (${e.message})` });
    }
  } else {
    text.split(/\r?\n/).forEach((raw, i) => {
      const line = raw.trim();
      if (!line || line.startsWith("#")) return;
      const ln = i + 1;
      if (/^[xyztuv]prv/i.test(line)) {
        items.push({ ok: false, ln, label: "Private key", detail: "remove it. Shorguard only needs public data" });
        return;
      }
      try {
        const req = JSON.parse(request_from_text(line, network, range));
        if (req.addresses.length) items.push({ ok: true, ln, label: "Address", detail: shortMid(line, 8, 6) });
        else if (req.raw_txs.length) items.push({ ok: true, ln, label: "Raw tx", detail: `${line.length / 2} bytes` });
        else {
          const isDesc = line.includes("(");
          items.push({ ok: true, ln, label: isDesc ? "Descriptor" : "xpub", detail: `derives up to ${descriptorCount(line, range)} addresses` });
        }
      } catch (e) {
        items.push({ ok: false, ln, label: `Line ${ln}`, detail: String(e).replace(/^line \d+: /, "") });
      }
    });
  }
  return { items, ok: items.filter((x) => x.ok).length, bad: items.filter((x) => !x.ok).length };
}

let detectTimer;
function scheduleDetect() {
  clearTimeout(detectTimer);
  detectTimer = setTimeout(renderDetect, 180);
}
function renderDetect() {
  if (!engineReady) return;
  const { items, ok, bad } = detect($("input").value);
  const summary = items.length === 0 ? ""
    : `${plural(ok, "input")} recognised${bad ? ` · ${plural(bad, "problem")}` : ""}`;
  $("detect-summary").textContent = summary;
  $("detect-list").replaceChildren(...items.slice(0, 60).map((it) => h("li", { class: `dchip ${it.ok ? "ok" : "bad"}` },
    it.ln ? h("span", { class: "ln" }, `L${it.ln}`) : null,
    h("b", {}, it.label),
    h("span", {}, it.detail),
  )));
}
$("input").addEventListener("input", scheduleDetect);
$("network").addEventListener("change", scheduleDetect);
$("range").addEventListener("input", scheduleDetect);

// ---------- Samples, files, drag and drop ----------

for (const btn of document.querySelectorAll("[data-sample]")) {
  btn.addEventListener("click", () => {
    const s = SAMPLES[btn.dataset.sample];
    $("input").value = s.input;
    $("evidence").value = s.evidence;
    if (s.evidence) document.querySelector(".evidence").open = true;
    $("network").value = "bitcoin";
    $("range").value = String(s.range ?? 20);
    renderDetect();
    $("input").focus();
  });
}

const MAX_FILE = 5 * 1024 * 1024;
async function loadFile(file) {
  if (!file) return;
  if (file.size > MAX_FILE) return showError("That file is larger than 5 MB. Split it, or paste the part you need.");
  $("input").value = await file.text(); // read locally; nothing is uploaded
  renderDetect();
  toast(`Loaded ${file.name}`);
}
$("open-file").addEventListener("click", () => $("file").click());
$("file").addEventListener("change", (e) => { loadFile(e.target.files[0]); e.target.value = ""; });

const zone = $("dropzone");
let dragDepth = 0;
zone.addEventListener("dragenter", (e) => { e.preventDefault(); dragDepth += 1; zone.classList.add("dragging"); });
zone.addEventListener("dragover", (e) => e.preventDefault());
zone.addEventListener("dragleave", () => { dragDepth -= 1; if (dragDepth <= 0) zone.classList.remove("dragging"); });
zone.addEventListener("drop", (e) => {
  e.preventDefault();
  dragDepth = 0;
  zone.classList.remove("dragging");
  loadFile(e.dataTransfer.files[0]);
});

// ---------- Checking ----------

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
      throw new Error(`Evidence file: invalid JSON (${e.message})`);
    }
  }
  return JSON.stringify(request);
}

/** The engine prefixes errors with "invalid input: ", sometimes twice; show the message itself. */
function cleanError(message) {
  const m = String(message).replace(/^(invalid input:\s*)+/i, "").trim();
  return m.charAt(0).toUpperCase() + m.slice(1);
}

function showError(message) {
  $("result").hidden = true;
  $("error").hidden = false;
  $("error-text").textContent = cleanError(message);
  $("error").scrollIntoView({ block: "nearest", behavior: "smooth" });
}

let report = null;
let lastJson = null;
let display = null; // The display report, aligned with report.outputs; null if unavailable.
const view = { level: null, query: "" };

async function check() {
  if (!engineReady) return;
  const btn = $("check");
  btn.disabled = true;
  btn.textContent = "Checking…";
  $("error").hidden = true;
  // Let the button repaint before the (synchronous) classification runs.
  await new Promise((r) => requestAnimationFrame(() => setTimeout(r, 0)));
  try {
    const requestJson = buildRequest();
    lastJson = classify_json(requestJson);
    report = JSON.parse(lastJson);
    try {
      display = JSON.parse(display_json(requestJson));
      if (display.outputs?.length !== report.outputs.length) display = null;
    } catch (_) {
      display = null; // The labels are optional; the BIP-362 report stands on its own.
    }
    view.level = null;
    view.query = "";
    $("search").value = "";
    renderReport();
    $("result").hidden = false;
    $("result").scrollIntoView({ block: "start", behavior: "smooth" });
  } catch (e) {
    showError(e instanceof Error ? e.message : e);
  } finally {
    btn.disabled = false;
    btn.textContent = "Check";
  }
}
$("check").addEventListener("click", check);
document.addEventListener("keydown", (e) => {
  if ((e.ctrlKey || e.metaKey) && e.key === "Enter") { e.preventDefault(); check(); }
});

// ---------- Rendering the report ----------

function counts() {
  return Object.fromEntries(LEVELS.map((l) => [l.code, report.summary.by_level[l.code]?.count ?? 0]));
}

function setLevelFilter(code) {
  view.level = view.level === code ? null : code;
  renderSummaryState();
  renderOutputs();
}

const tooltip = $("tooltip");
function showTip(e, text) {
  tooltip.textContent = text;
  tooltip.hidden = false;
  const x = Math.min(e.clientX + 12, window.innerWidth - tooltip.offsetWidth - 8);
  tooltip.style.left = `${Math.max(8, x)}px`;
  tooltip.style.top = `${e.clientY + 16}px`;
}
function hideTip() { tooltip.hidden = true; }

function renderReport() {
  const c = counts();
  const total = report.outputs.length;
  $("total").textContent = total;
  $("total-label").textContent = total === 1 ? "output checked" : "outputs checked";
  const src = report.sources.map((s) => s.kind.replaceAll("_", " ")).join(", ") || "none";
  $("result-meta").textContent =
    `Network: ${report.chain.network} · Rules: BIP-362 draft v${report.rules.bip362_draft_version} · Evidence: ${src}`;

  // Segmented bar: one block per level present, width = share.
  $("segbar").replaceChildren(...LEVELS.filter((l) => c[l.code] > 0).map((l) => {
    const pct = Math.round((c[l.code] / total) * 100);
    const label = `${l.name}: ${c[l.code]} of ${total} (${pct}%)`;
    const seg = h("button", { type: "button", class: `seg ${l.cls}`, "aria-label": label, "data-level": l.code });
    seg.style.flexGrow = String(c[l.code]);
    seg.addEventListener("click", () => setLevelFilter(l.code));
    seg.addEventListener("mousemove", (e) => showTip(e, label));
    seg.addEventListener("mouseleave", hideTip);
    return seg;
  }));
  $("segbar").hidden = total === 0;

  $("tiles").replaceChildren(...LEVELS.map((l) => {
    const n = c[l.code];
    const pct = total ? Math.round((n / total) * 100) : 0;
    return h("button", {
      type: "button", class: `tile ${l.cls}`, "data-level": l.code, disabled: n === 0,
      "aria-label": `${l.name}: ${n}. ${n ? "Show only these outputs" : ""}`,
      onclick: () => setLevelFilter(l.code),
    },
      icon(l.icon),
      h("span", { class: "tile-count" }, String(n), n ? h("small", {}, `${pct}%`) : null),
      h("span", { class: "tile-name" }, l.name),
    );
  }));

  renderUxSummary();

  const listItems = (id, items) => $(id).replaceChildren(...items.map((t) => h("li", {}, t)));
  listItems("counted", report.counted);
  listItems("not-counted", report.not_counted);
  $("json").textContent = lastJson;
  $("disclaimer").textContent = report.disclaimer;

  renderSummaryState();
  renderOutputs();
}

function renderUxSummary() {
  const box = $("ux-summary");
  if (!display) { box.hidden = true; return; }
  const parts = UX_ORDER.filter((code) => display.summary[code] > 0).map((code) =>
    h("span", { class: `ux ${UX[code].cls}` }, `${display.summary[code]} ${display.labels[code].label}`));
  $("ux-counts").replaceChildren(...parts);
  $("ux-disclaimer").textContent = display.disclaimer;
  box.hidden = report.outputs.length === 0;
}

/** The wallet-UX badge of one output, or null without a display report. */
function uxBadge(d) {
  if (!d) return null;
  const u = UX[d.display_level] ?? UX.UNDETERMINED;
  return h("span", { class: `ux ${u.cls}`, title: "Wallet-UX label (Bitcoin Design guide). Not a BIP-362 level." },
    u.icon ? icon(u.icon) : null,
    h("span", { class: "visually-hidden" }, "Wallet-UX label: "),
    d.label);
}

function renderSummaryState() {
  for (const el of document.querySelectorAll("#tiles .tile, #segbar .seg")) {
    el.setAttribute("aria-pressed", String(view.level === el.dataset.level));
  }
  $("tiles").classList.toggle("filtering", !!view.level);
  $("segbar").classList.toggle("filtering", !!view.level);
}

function outputRow(o, index) {
  const l = LEVEL_BY_CODE[o.level];
  const d = display?.outputs[index];
  const where = o.address ?? (o.outpoint ? `${o.outpoint.txid}:${o.outpoint.vout}` : o.script_pubkey);
  const action = ACTIONS[o.action_key] ?? o.action_key;

  const kv = [];
  const row = (k, value, copyable) => kv.push(
    h("dt", {}, k),
    h("dd", {}, h("span", { class: copyable ? "mono" : "" }, value),
      copyable ? h("button", {
        type: "button", class: "copy-btn", "aria-label": `Copy ${k.toLowerCase()}`,
        onclick: (e) => { e.preventDefault(); copy(value, `${k} copied`); },
      }, icon("i-copy")) : null),
  );
  if (o.address) row("Address", o.address, true);
  row("scriptPubKey", o.script_pubkey, true);
  if (o.outpoint) row("Outpoint", `${o.outpoint.txid}:${o.outpoint.vout}`, true);
  row("Type", o.output_type);
  if (d) {
    kv.push(h("dt", {}, "Wallet-UX label"),
      h("dd", {}, h("span", {}, uxBadge(d), " ", h("span", { class: "hint" }, "Bitcoin Design guide, not a BIP-362 level"))));
  }
  if (o.value_sat != null) row("Value", `${o.value_sat.toLocaleString("en-US")} sat`);
  kv.push(h("dt", {}, "Reason codes"),
    h("dd", {}, h("span", {}, ...o.reasons.map((r) => h("span", { class: "tag" }, r)),
      ...o.flags.map((f) => h("span", { class: "tag" }, f)))));

  return h("details", { class: `out ${l.cls}`, "data-index": index },
    h("summary", { class: "out-row-grid" },
      h("span", { class: "lvl" }, h("span", { class: "lvl-name" }, icon(l.icon), l.name), uxBadge(d)),
      h("span", { class: "addr", title: where }, shortMid(where, 18, 14)),
      h("span", { class: "otype" }, o.output_type),
      h("span", { class: "oaction" }, action),
      icon("i-chevron", "ico chev"),
      h("span", { class: "meta-line" }, h("span", { class: "mono" }, o.output_type), h("span", {}, action)),
    ),
    h("div", { class: "out-body" },
      h("div", { class: "why" },
        ...o.reasons.map((r) => h("p", {}, REASONS[r] ?? r)),
        ...o.flags.map((f) => h("p", {}, FLAGS[f] ?? f)),
        h("p", { class: "why-action" }, l.action),
      ),
      d && d.display_level !== "NONE"
        ? h("p", { class: `ux-note ${(UX[d.display_level] ?? UX.UNDETERMINED).cls}` },
          h("b", {}, `${d.label}: `), d.note)
        : null,
      h("dl", { class: "kv" }, ...kv),
    ),
  );
}

function renderOutputs() {
  const q = view.query.trim().toLowerCase();
  const matches = report.outputs
    .map((o, i) => [o, i])
    .filter(([o]) => !view.level || o.level === view.level)
    .filter(([o, i]) => !q || [o.address, o.script_pubkey, o.output_type, o.outpoint?.txid, display?.outputs[i]?.label]
      .some((v) => v && v.toLowerCase().includes(q)));
  const LIMIT = 500;
  $("outputs").replaceChildren(...matches.slice(0, LIMIT).map(([o, i]) => outputRow(o, i)));
  const total = report.outputs.length;
  $("shown").textContent = matches.length === total ? `(${total})` : `(${matches.length} of ${total})`;
  $("empty").hidden = matches.length > 0;
  $("clear-filter").hidden = !view.level && !q;
}
$("search").addEventListener("input", (e) => { view.query = e.target.value; renderOutputs(); });
$("clear-filter").addEventListener("click", () => {
  view.level = null; view.query = ""; $("search").value = "";
  renderSummaryState(); renderOutputs();
});

// ---------- JSON report ----------

$("copy-json").addEventListener("click", () => lastJson && copy(lastJson, "Report copied"));
$("download").addEventListener("click", () => {
  if (!lastJson) return;
  // A local blob download; nothing leaves the browser.
  const url = URL.createObjectURL(new Blob([lastJson], { type: "application/json" }));
  const a = h("a", { href: url, download: "shorguard-report.json" });
  a.click();
  URL.revokeObjectURL(url);
  toast("Saved shorguard-report.json");
});

// ---------- Start ----------

try {
  await init();
  engineReady = true;
  const v = core_version();
  $("version").textContent = `Engine ${v} · WebAssembly`;
  $("footer-version").textContent = `shorguard ${v}.`;
  $("check").textContent = "Check";
  $("check").disabled = false;
  renderDetect();
} catch (e) {
  showError(`Could not load the WebAssembly module (${e.message ?? e}). Build it with web/build.sh and serve this folder over http://localhost; browsers do not load modules from file:// URLs.`);
}
if (document.readyState === "complete") startRequestCounter();
else window.addEventListener("load", startRequestCounter);
