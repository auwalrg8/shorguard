// Builds the three Shorguard logo options as self-contained SVGs.
// The wordmark is converted to outlines (Inter, SIL OFL) so it renders identically everywhere.
// Usage: node make-logos.mjs   (then render-previews.ps1 for PNG previews)
import fs from "node:fs";
import path from "node:path";
import { fileURLToPath } from "node:url";
import opentype from "opentype.js";

const here = path.dirname(fileURLToPath(import.meta.url));
const fontFile = (w) =>
  path.join(here, "node_modules/@fontsource/inter/files", `inter-latin-${w}-normal.woff`);
const fonts = {
  600: opentype.loadSync(fontFile(600)),
  700: opentype.loadSync(fontFile(700)),
  800: opentype.loadSync(fontFile(800)),
};

const ORANGE = "#F7931A";
const DARK = "#0B0B0D";
const WHITE = "#FFFFFF";

// Text -> outline path with manual tracking (em fraction) and kerning.
function textPath(str, { weight = 800, size = 100, tracking = 0, x = 0, y = 0 }) {
  const font = fonts[weight];
  const scale = size / font.unitsPerEm;
  let cx = x;
  const parts = [];
  const glyphs = font.stringToGlyphs(str);
  glyphs.forEach((g, i) => {
    parts.push(g.getPath(cx, y, size).toPathData(2));
    cx += g.advanceWidth * scale;
    if (i < glyphs.length - 1) {
      cx += font.getKerningValue(g, glyphs[i + 1]) * scale + tracking * size;
    }
  });
  return { d: parts.join(""), width: cx - x };
}

// Several runs of text, each with its own colour, laid out on one baseline.
function wordmark(runs, opts) {
  let x = opts.x;
  const out = [];
  for (const r of runs) {
    const t = textPath(r.text, { ...opts, x });
    out.push(`<path fill="${r.fill}" d="${t.d}"/>`);
    x += t.width + (opts.tracking || 0) * opts.size;
  }
  return { svg: out.join(""), width: x - opts.x - (opts.tracking || 0) * opts.size };
}

// ---- Marks (256 x 256 viewBox) ----------------------------------------------------------
// Each takes a palette { accent, ink, bg } so it can be drawn on dark or on orange.

// A: shield outline + check mark + horizontal scan line.
const markA = ({ accent, ink }) => `
  <path d="M128 18 L218 50 V120 C218 178 180 218 128 238 C76 218 38 178 38 120 V50 Z"
        fill="none" stroke="${accent}" stroke-width="13" stroke-linejoin="round"/>
  <path d="M60 86 H196" stroke="${ink}" stroke-width="6" stroke-linecap="round" opacity="0.9"/>
  <path d="M84 134 L114 164 L174 104" fill="none" stroke="${accent}" stroke-width="15"
        stroke-linecap="round" stroke-linejoin="round"/>`;

// B: padlock (white shackle, orange body) with scanner corner brackets around a check.
const markB = ({ accent, ink }) => {
  const br = (x, y, dx, dy) => `M${x} ${y + dy * 18} V${y} H${x + dx * 18}`;
  return `
  <path d="M82 112 V82 A46 46 0 0 1 174 82 V112" fill="none" stroke="${ink}" stroke-width="13"
        stroke-linecap="round"/>
  <rect x="44" y="108" width="168" height="124" rx="20" fill="none" stroke="${accent}"
        stroke-width="13"/>
  <path d="${br(80, 136, 1, 1)} ${br(176, 136, -1, 1)} ${br(80, 204, 1, -1)} ${br(176, 204, -1, -1)}"
        fill="none" stroke="${ink}" stroke-width="6" stroke-linecap="round" stroke-linejoin="round"/>
  <path d="M102 170 L121 189 L156 151" fill="none" stroke="${accent}" stroke-width="12"
        stroke-linecap="round" stroke-linejoin="round"/>`;
};

// C: solid shield with a padlock cut out of it; the keyhole is a check mark.
const markC = ({ accent, bg }) => `
  <path d="M128 14 L222 48 V120 C222 180 182 220 128 242 C74 220 34 180 34 120 V48 Z"
        fill="${accent}"/>
  <path d="M100 120 V100 A28 28 0 0 1 156 100 V120" fill="none" stroke="${bg}" stroke-width="12"
        stroke-linecap="round"/>
  <rect x="78" y="116" width="100" height="78" rx="12" fill="${bg}"/>
  <path d="M106 156 L122 172 L152 140" fill="none" stroke="${accent}" stroke-width="11"
        stroke-linecap="round" stroke-linejoin="round"/>`;

const options = {
  a: {
    name: "Shield + check + scan line",
    mark: markA,
    words: (p) => [{ text: "SHORGUARD", fill: p.ink }],
    weight: 800,
    tracking: 0.06,
  },
  b: {
    name: "Padlock + scanner brackets",
    mark: markB,
    words: (p) => [
      { text: "Shor", fill: p.ink },
      { text: "guard", fill: p.accent },
    ],
    weight: 700,
    tracking: -0.01,
    joinRuns: true,
  },
  c: {
    name: "Solid shield + padlock with check keyhole",
    mark: markC,
    words: (p) => [
      { text: "SHOR", fill: p.accent },
      { text: "GUARD", fill: p.ink },
    ],
    weight: 800,
    tracking: 0.04,
    joinRuns: true,
    tagline: "PUBLIC-KEY EXPOSURE CHECK",
  },
};

const palettes = {
  dark: { accent: ORANGE, ink: WHITE, bg: DARK },
  orange: { accent: DARK, ink: WHITE, bg: ORANGE },
};

function lockup(opt, pal, { background = false } = {}) {
  const markSize = 256;
  const gap = 56;
  const size = 132;
  const baseline = opt.tagline ? 148 : 172;
  const runs = opt.words(pal);
  const wm = wordmark(runs, { weight: opt.weight, size, tracking: opt.tracking, x: markSize + gap, y: baseline });
  let tag = "";
  let width = markSize + gap + wm.width;
  if (opt.tagline) {
    const t = textPath(opt.tagline, { weight: 600, size: 34, tracking: 0.18, x: markSize + gap + 4, y: 214 });
    tag = `<path fill="${pal.ink}" opacity="0.75" d="${t.d}"/>`;
    width = Math.max(width, markSize + gap + 4 + t.width);
  }
  const pad = 40;
  const W = Math.ceil(width + pad * 2);
  const H = markSize + pad * 2;
  const bgRect = background ? `<rect width="${W}" height="${H}" fill="${pal.bg}"/>` : "";
  return `<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 ${W} ${H}" width="${W}" height="${H}">
${bgRect}<g transform="translate(${pad} ${pad})">${opt.mark(pal)}${wm.svg}${tag}</g>
</svg>
`;
}

function markOnly(opt, pal, { background = false } = {}) {
  const bgRect = background ? `<rect width="256" height="256" rx="48" fill="${pal.bg}"/>` : "";
  return `<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 256 256" width="256" height="256">
${bgRect}${opt.mark(pal)}
</svg>
`;
}

for (const [key, opt] of Object.entries(options)) {
  const dir = path.join(here, `option-${key}`);
  fs.mkdirSync(dir, { recursive: true });
  fs.writeFileSync(path.join(dir, `shorguard-logo-${key}.svg`), lockup(opt, palettes.dark));
  fs.writeFileSync(path.join(dir, `shorguard-logo-${key}-on-orange.svg`), lockup(opt, palettes.orange));
  fs.writeFileSync(path.join(dir, `shorguard-mark-${key}.svg`), markOnly(opt, palettes.dark));
  fs.writeFileSync(path.join(dir, `shorguard-icon-${key}.svg`), markOnly(opt, palettes.dark, { background: true }));

  // Preview sheet: lockup on dark (with faint padlock pattern), lockup on orange, icon sizes.
  const html = `<!DOCTYPE html><html><head><meta charset="utf-8"><style>
  html,body{margin:0;width:1600px;height:1000px;background:${DARK};font-family:sans-serif}
  .dark{position:absolute;left:0;top:0;width:1600px;height:560px;display:flex;align-items:center;justify-content:center;
    background:${DARK} url("data:image/svg+xml;utf8,${encodeURIComponent(
      `<svg xmlns='http://www.w3.org/2000/svg' width='120' height='120' viewBox='0 0 120 120'><g fill='none' stroke='white' stroke-opacity='0.05' stroke-width='3'><path d='M44 58 V46 a16 16 0 0 1 32 0 V58'/><rect x='36' y='56' width='48' height='38' rx='7'/></g></svg>`
    )}")}
  .dark img{width:1100px}
  .orange{position:absolute;left:0;top:560px;width:1000px;height:440px;background:${ORANGE};display:flex;align-items:center;justify-content:center}
  .orange img{width:820px}
  .icons{position:absolute;left:1000px;top:560px;width:600px;height:440px;display:flex;align-items:center;justify-content:center;gap:40px;background:#141418}
  .label{position:absolute;left:24px;top:18px;color:#8a8a92;font-size:22px;letter-spacing:.08em}
  </style></head><body>
  <div class="dark"><img src="shorguard-logo-${key}.svg"></div>
  <div class="orange"><img src="shorguard-logo-${key}-on-orange.svg"></div>
  <div class="icons"><img src="shorguard-icon-${key}.svg" width="192"><img src="shorguard-icon-${key}.svg" width="96"><img src="shorguard-icon-${key}.svg" width="48"><img src="shorguard-icon-${key}.svg" width="24"></div>
  <div class="label">OPTION ${key.toUpperCase()}: ${opt.name.toUpperCase()}</div>
  </body></html>`;
  fs.writeFileSync(path.join(dir, "preview.html"), html);
  console.log(`option-${key}: written`);
}
