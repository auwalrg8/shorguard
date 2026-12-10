import React from 'react';
import {interpolate, useCurrentFrame} from 'remotion';
import {CAPTIONS, HIGHLIGHT, sceneAt} from '../data/timeline';
import {TOKENS} from '../data/timing';
import {SCENES} from '../scenes';
import {C, FONT} from './primitives';

export type Layout = 'portrait' | 'square';

/** Split a caption group into runs of highlighted / plain words, so a phrase is one span. */
function runs(tokens: number[]): {hl: boolean; tokens: number[]}[] {
  const out: {hl: boolean; tokens: number[]}[] = [];
  for (const i of tokens) {
    const hl = HIGHLIGHT.has(i);
    const last = out[out.length - 1];
    if (last && last.hl === hl) last.tokens.push(i);
    else out.push({hl, tokens: [i]});
  }
  return out;
}

/**
 * Burned-in captions: the script's words, exactly as written, in groups of a few words.
 * Storyboard highlight words are orange (on orange title cards: white on a dark chip).
 */
export const Caption: React.FC<{layout: Layout}> = ({layout}) => {
  const f = useCurrentFrame();
  const g = CAPTIONS.find((c) => f >= c.from && f < c.to);
  if (!g) return null;
  const onOrange = SCENES[sceneAt(f)].bg === 'orange';
  const opacity = interpolate(f, [g.from, g.from + 6, g.to - 6, g.to], [0, 1, 1, 0], {
    extrapolateLeft: 'clamp',
    extrapolateRight: 'clamp',
  });
  const rise = interpolate(f, [g.from, g.from + 8], [10, 0], {extrapolateLeft: 'clamp', extrapolateRight: 'clamp'});
  const portrait = layout === 'portrait';
  return (
    <div
      style={{
        position: 'absolute',
        left: 60,
        right: 60,
        top: portrait ? 1470 : 880,
        height: portrait ? 260 : 180,
        display: 'flex',
        alignItems: 'center',
        justifyContent: 'center',
        textAlign: 'center',
        opacity,
        transform: `translateY(${rise}px)`,
      }}
    >
      <div
        style={{
          fontFamily: FONT,
          fontWeight: 700,
          fontSize: portrait ? 58 : 48,
          lineHeight: 1.28,
          // Two-line captions split evenly, never leaving one word alone on a line.
          textWrap: 'balance',
          color: onOrange ? C.ink : C.white,
          textShadow: onOrange ? 'none' : '0 2px 14px rgba(0,0,0,0.85)',
        }}
      >
        {runs(g.tokens).map((run, k) => {
          const style: React.CSSProperties = run.hl
            ? onOrange
              ? {color: C.white, background: C.ink, borderRadius: 10, padding: '0 0.14em', boxDecorationBreak: 'clone', WebkitBoxDecorationBreak: 'clone'}
              : {color: C.orange}
            : {};
          return (
            <React.Fragment key={run.tokens[0]}>
              {k > 0 ? ' ' : ''}
              <span style={style}>{run.tokens.map((i) => TOKENS[i].text).join(' ')}</span>
            </React.Fragment>
          );
        })}
      </div>
    </div>
  );
};
