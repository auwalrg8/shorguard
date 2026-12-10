import React from 'react';
import {C, FONT, MONO} from './primitives';

export type Seg = {t: string; c?: string; bold?: boolean};

/** Colour the level names the way the result cards do. */
export function colorize(line: string): Seg[] {
  const re = /(EXPOSED_AT_REST|EXPOSED_ON_SPEND|NOT_EXPOSED|UNDETERMINED)/g;
  const colors: Record<string, string> = {
    EXPOSED_AT_REST: C.red,
    EXPOSED_ON_SPEND: C.amber,
    NOT_EXPOSED: C.green,
    UNDETERMINED: C.grey,
  };
  return line
    .split(re)
    .filter((t) => t !== '')
    .map((t) => (colors[t] ? {t, c: colors[t], bold: true} : {t}));
}

export type Highlight = {line: number; color: string; opacity: number};

/**
 * A terminal window: a typed command, then output lines printed one by one.
 * Positioned by its top-left corner in stage coordinates.
 */
export const TerminalCard: React.FC<{
  x: number;
  y: number;
  w: number;
  h: number;
  command: string;
  /** Characters of the command typed so far. */
  typed: number;
  lines: string[];
  /** Output lines shown so far. */
  shown: number;
  highlights?: Highlight[];
  opacity?: number;
  cursorOn?: boolean;
  fontSize?: number;
}> = ({x, y, w, h, command, typed, lines, shown, highlights = [], opacity = 1, cursorOn = true, fontSize = 21}) => {
  if (opacity <= 0) return null;
  const n = Math.min(command.length, Math.floor(typed));
  const done = n >= command.length;
  const cursor = (
    <span style={{display: 'inline-block', width: '0.6em', height: '1.1em', verticalAlign: 'text-bottom', background: cursorOn ? C.white : 'transparent'}} />
  );
  return (
    <div
      style={{
        position: 'absolute',
        left: x,
        top: y,
        width: w,
        height: h,
        opacity,
        borderRadius: 22,
        border: '3px solid rgba(255,255,255,0.22)',
        background: '#121216',
        overflow: 'hidden',
        boxShadow: '0 30px 80px rgba(0,0,0,0.5)',
      }}
    >
      <div
        style={{
          height: 54,
          display: 'flex',
          alignItems: 'center',
          gap: 12,
          padding: '0 22px',
          borderBottom: '2px solid rgba(255,255,255,0.1)',
          background: '#18181D',
        }}
      >
        {['#E5484D', '#FFC53D', '#3DD68C'].map((c) => (
          <div key={c} style={{width: 16, height: 16, borderRadius: 8, background: c, opacity: 0.85}} />
        ))}
        <span style={{marginLeft: 14, color: C.muted, fontFamily: FONT, fontWeight: 600, fontSize: 22}}>Terminal</span>
      </div>
      <div
        style={{
          padding: '22px 26px',
          fontFamily: MONO,
          fontSize,
          lineHeight: 1.42,
          color: '#E4E4E8',
          whiteSpace: 'pre-wrap',
          overflowWrap: 'anywhere',
        }}
      >
        <div>
          <span style={{color: C.orange, fontWeight: 700}}>$ </span>
          {command.slice(0, n)}
          {!done || shown === 0 ? cursor : null}
        </div>
        {lines.slice(0, shown).map((line, i) => {
          const hl = highlights.find((h) => h.line === i);
          // Wrapped report fields ("    reason:   …") continue under their value column.
          const hang = /^\s+[\w ]+:\s+/.exec(line)?.[0].length ?? 0;
          return (
            <div
              key={i}
              style={{
                minHeight: '1.42em',
                margin: '0 -10px',
                padding: '0 10px',
                paddingLeft: `calc(10px + ${hang}ch)`,
                textIndent: `-${hang}ch`,
                borderRadius: 6,
                background: hl ? hexA(hl.color, 0.2 * hl.opacity) : undefined,
                boxShadow: hl ? `inset 4px 0 0 ${hexA(hl.color, hl.opacity)}` : undefined,
              }}
            >
              {colorize(line).map((s, k) => (
                <span key={k} style={{color: s.c, fontWeight: s.bold ? 700 : 400}}>
                  {s.t}
                </span>
              ))}
            </div>
          );
        })}
      </div>
    </div>
  );
};

function hexA(hex: string, a: number) {
  const n = parseInt(hex.slice(1), 16);
  return `rgba(${(n >> 16) & 255},${(n >> 8) & 255},${n & 255},${a})`;
}
