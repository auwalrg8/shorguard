// Copies the generated audio, the logo and the fonts into public/, and merges the voice
// timeline (../audio/timeline.json) with the per-section word timings (../audio/vo-*.json)
// into src/generated/voice.json, which drives every scene and caption.
import fs from 'node:fs';
import path from 'node:path';
import {fileURLToPath} from 'node:url';

const video = path.resolve(path.dirname(fileURLToPath(import.meta.url)), '..');
const explainer = path.resolve(video, '..');
const pub = path.join(video, 'public');

function copy(from, to) {
  if (!fs.existsSync(from)) throw new Error(`Missing ${path.relative(explainer, from)}. See ../README.md.`);
  fs.mkdirSync(path.dirname(to), {recursive: true});
  const a = fs.statSync(from);
  const b = fs.existsSync(to) ? fs.statSync(to) : null;
  if (!b || b.size !== a.size || b.mtimeMs < a.mtimeMs) fs.copyFileSync(from, to);
}

// Audio: the final mix (voice + ducked music) from tools/make_audio.py.
copy(path.join(explainer, 'audio/mix.wav'), path.join(pub, 'audio/mix.wav'));

// Logo: option C.
for (const f of ['shorguard-logo-c.svg', 'shorguard-logo-c-on-orange.svg', 'shorguard-mark-c.svg']) {
  copy(path.join(explainer, 'logo/option-c', f), path.join(pub, 'logo', f));
}

// Sabi Wallet wordmark, supplied by the Sabi Wallet project (end card).
copy(path.join(explainer, 'logo/sabi_wordmark.png'), path.join(pub, 'logo/sabi_wordmark.png'));

// Fonts (SIL OFL): Inter for text, JetBrains Mono for terminal output.
const fonts = [
  ['@fontsource/inter', 'inter-latin-400-normal.woff2'],
  ['@fontsource/inter', 'inter-latin-600-normal.woff2'],
  ['@fontsource/inter', 'inter-latin-700-normal.woff2'],
  ['@fontsource/inter', 'inter-latin-800-normal.woff2'],
  ['@fontsource/jetbrains-mono', 'jetbrains-mono-latin-400-normal.woff2'],
  ['@fontsource/jetbrains-mono', 'jetbrains-mono-latin-700-normal.woff2'],
];
for (const [pkg, file] of fonts) {
  copy(path.join(video, 'node_modules', pkg, 'files', file), path.join(pub, 'fonts', file));
}

// Voice timing.
const timeline = JSON.parse(fs.readFileSync(path.join(explainer, 'audio/timeline.json'), 'utf8'));
const sections = timeline.sections.map((s) => {
  const words = JSON.parse(fs.readFileSync(path.join(explainer, 'audio', s.timings), 'utf8'));
  return {
    section: s.section,
    title: s.title,
    start: s.start,
    duration: s.duration,
    lines: words.lines,
    words: words.words,
  };
});
const out = path.join(video, 'src/generated/voice.json');
fs.mkdirSync(path.dirname(out), {recursive: true});
fs.writeFileSync(out, JSON.stringify({total_duration: timeline.total_duration, sections}, null, 2));
console.log(`assets synced; timeline ${timeline.total_duration}s, ${sections.length} sections`);
