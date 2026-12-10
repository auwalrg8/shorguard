// Local font files (SIL OFL), copied into public/fonts by scripts/sync-assets.mjs.
// loadFont() holds the render until each face is ready.
import {loadFont} from '@remotion/fonts';
import {staticFile} from 'remotion';

const faces: [family: string, file: string, weight: string][] = [
  ['Inter', 'inter-latin-400-normal.woff2', '400'],
  ['Inter', 'inter-latin-600-normal.woff2', '600'],
  ['Inter', 'inter-latin-700-normal.woff2', '700'],
  ['Inter', 'inter-latin-800-normal.woff2', '800'],
  ['JetBrains Mono', 'jetbrains-mono-latin-400-normal.woff2', '400'],
  ['JetBrains Mono', 'jetbrains-mono-latin-700-normal.woff2', '700'],
];

for (const [family, file, weight] of faces) {
  loadFont({family, url: staticFile(`fonts/${file}`), weight, format: 'woff2'});
}
