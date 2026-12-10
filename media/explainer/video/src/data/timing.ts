// Turns the voice timing (src/generated/voice.json, built by scripts/sync-assets.mjs) into
// tokens: every word of the approved script, with the time it is spoken. Scenes, cues and
// captions are all computed from these tokens, so visuals stay in sync with the voice.
import voice from '../generated/voice.json';

export const FPS = 60;

type Word = {text: string; start: number; end: number};
type Section = {
  section: number;
  title: string;
  start: number;
  duration: number;
  lines: string[];
  words: Word[];
};

export type Token = {
  /** The word exactly as written in script.md, with its punctuation. */
  text: string;
  norm: string;
  /** Seconds from the start of the video. */
  start: number;
  end: number;
  section: number;
  /** Index of the script line (sentence) within its section. */
  line: number;
  index: number;
};

export const norm = (s: string) => s.toLowerCase().replace(/[^a-z0-9]/g, '');

export const TOTAL_SECONDS: number = voice.total_duration;
export const TOTAL_FRAMES = Math.ceil(TOTAL_SECONDS * FPS);
export const sec = (s: number) => Math.round(s * FPS);

/**
 * Match the script's words to the voice's WordBoundary events. One spoken "word" can cover
 * several script words (edge-tts reports "35.4 percent" as one), so script words are
 * gathered until their letters match the spoken word, and its time is shared between them.
 */
function alignSection(s: Section): Omit<Token, 'index'>[] {
  const script: {text: string; norm: string; line: number}[] = [];
  s.lines.forEach((line, li) => {
    for (const text of line.split(/\s+/).filter(Boolean)) script.push({text, norm: norm(text), line: li});
  });
  const out: Omit<Token, 'index'>[] = [];
  let i = 0;
  for (const w of s.words) {
    const target = norm(w.text);
    const group: typeof script = [];
    let acc = '';
    while (i < script.length && acc.length < target.length) {
      acc += script[i].norm;
      group.push(script[i]);
      i++;
    }
    if (acc !== target) {
      throw new Error(
        `Voice/script mismatch in section ${s.section}: voice said "${w.text}", script has "${group
          .map((g) => g.text)
          .join(' ')}"`,
      );
    }
    const weight = group.reduce((a, g) => a + Math.max(1, g.norm.length), 0);
    let t = w.start;
    for (const g of group) {
      const d = ((w.end - w.start) * Math.max(1, g.norm.length)) / weight;
      out.push({text: g.text, norm: g.norm, line: g.line, section: s.section, start: s.start + t, end: s.start + t + d});
      t += d;
    }
  }
  // Script tokens with no letters (a dash, say) have no voice event; attach them to the last word.
  for (; i < script.length; i++) {
    if (script[i].norm !== '') throw new Error(`Script word "${script[i].text}" was never spoken`);
    const last = out[out.length - 1];
    out.push({...script[i], section: s.section, start: last.end, end: last.end});
  }
  return out;
}

export const TOKENS: Token[] = (voice.sections as Section[])
  .flatMap(alignSection)
  .map((t, index) => ({...t, index}));

/** Find a phrase among tokens [from, to). Returns the token index of each occurrence. */
export function findPhrase(phrase: string, from = 0, to = TOKENS.length): number[] {
  const want = phrase.split(/\s+/).map(norm).filter(Boolean);
  const hits: number[] = [];
  for (let i = from; i + want.length <= to; i++) {
    if (want.every((w, k) => TOKENS[i + k].norm === w)) hits.push(i);
  }
  return hits;
}

export function firstTokenOfLine(section: number, line: number): number {
  const i = TOKENS.findIndex((t) => t.section === section && t.line === line);
  if (i < 0) throw new Error(`No script line ${line} in section ${section}`);
  return i;
}
