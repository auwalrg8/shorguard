// Scene timings, cues, caption groups and highlighted words, all derived from the voice.
import {SCENES} from '../scenes';
import type {Cue} from '../scenes/types';
import {findPhrase, firstTokenOfLine, norm, sec, TOKENS, TOTAL_FRAMES} from './timing';

/** Scenes start this long before their first spoken word. */
const LEAD = 0.3;

export type SceneTiming = {
  from: number;
  duration: number;
  /** Tokens spoken during this scene: [tokFrom, tokTo). */
  tokFrom: number;
  tokTo: number;
  fadeIn: number;
  fadeOut: number;
};

const firsts = SCENES.map((s) => firstTokenOfLine(s.section, s.line));

export const TIMINGS: SceneTiming[] = SCENES.map((s, k) => {
  const last = k === SCENES.length - 1;
  const from = k === 0 ? 0 : sec(TOKENS[firsts[k]].start - LEAD);
  const to = last ? TOTAL_FRAMES : sec(TOKENS[firsts[k + 1]].start - LEAD);
  return {
    from,
    duration: to - from,
    tokFrom: firsts[k],
    tokTo: last ? TOKENS.length : firsts[k + 1],
    fadeIn: s.cont ? 0 : s.fadeIn ?? 14,
    fadeOut: last || SCENES[k + 1].cont ? 0 : SCENES[k + 1].fadeIn ?? 12,
  };
});

const words = (phrase: string) => phrase.split(/\s+/).filter((w) => norm(w) !== '').length;

export function makeCue(k: number): Cue {
  const t = TIMINGS[k];
  return (phrase, {n = 0, end = false} = {}) => {
    const hits = findPhrase(phrase, t.tokFrom, t.tokTo);
    if (hits.length <= n) throw new Error(`Scene ${SCENES[k].id}: cue "${phrase}" (#${n}) is not in its voiceover`);
    const tok = end ? TOKENS[hits[n] + words(phrase) - 1] : TOKENS[hits[n]];
    return sec(end ? tok.end : tok.start) - t.from;
  };
}

/** Token indexes whose caption word is highlighted in orange. */
export const HIGHLIGHT = new Set<number>();
SCENES.forEach((s, k) => {
  const t = TIMINGS[k];
  for (const h of s.highlights) {
    const hits = findPhrase(h, t.tokFrom, t.tokTo);
    if (!hits.length) throw new Error(`Scene ${s.id}: highlight "${h}" is not in its voiceover`);
    for (const i of hits) for (let j = 0; j < words(h); j++) HIGHLIGHT.add(i + j);
  }
});

export function sceneAt(frame: number): number {
  for (let k = TIMINGS.length - 1; k >= 0; k--) if (frame >= TIMINGS[k].from) return k;
  return 0;
}

// ---- Caption groups ----------------------------------------------------------------------

export type CaptionGroup = {tokens: number[]; from: number; to: number};

const MAX_CHARS = 38;

function buildGroups(): CaptionGroup[] {
  const groups: number[][] = [];
  let cur: number[] = [];
  const len = (g: number[]) => g.map((i) => TOKENS[i].text).join(' ').length;
  TOKENS.forEach((tok, i) => {
    const prev = cur.length ? TOKENS[cur[cur.length - 1]] : null;
    const newLine = prev && (prev.section !== tok.section || prev.line !== tok.line);
    if (cur.length && (newLine || len(cur) + 1 + tok.text.length > MAX_CHARS)) {
      groups.push(cur);
      cur = [];
    }
    cur.push(i);
    const text = tok.text;
    if (/[.?!]$/.test(text) || (/[,:]$/.test(text) && len(cur) >= 16)) {
      groups.push(cur);
      cur = [];
    }
  });
  if (cur.length) groups.push(cur);
  return groups.map((g, k) => {
    const from = sec(TOKENS[g[0]].start) - 4;
    const naturalEnd = sec(TOKENS[g[g.length - 1]].end + 0.7);
    const next = groups[k + 1];
    const to = next ? Math.min(naturalEnd, sec(TOKENS[next[0]].start) - 4) : Math.min(naturalEnd + 60, TOTAL_FRAMES);
    return {tokens: g, from, to};
  });
}

export const CAPTIONS = buildGroups();
