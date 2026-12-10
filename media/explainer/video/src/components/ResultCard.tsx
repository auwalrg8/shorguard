import React from 'react';
import {At, C, FONT} from './primitives';

export type Level = 'EXPOSED_AT_REST' | 'EXPOSED_ON_SPEND' | 'NOT_EXPOSED' | 'UNDETERMINED';

// The four BIP-362 draft exposure levels, as Shorguard reports them.
export const LEVELS: Record<Level, {label: string; color: string; note?: string}> = {
  EXPOSED_AT_REST: {label: 'EXPOSED AT REST', color: C.red},
  EXPOSED_ON_SPEND: {label: 'EXPOSED ON SPEND', color: C.amber},
  // The draft says no deployed output type qualifies for NOT_EXPOSED.
  NOT_EXPOSED: {label: 'NOT EXPOSED', color: C.green, note: '(none today)'},
  UNDETERMINED: {label: 'UNDETERMINED', color: C.grey},
};

export const ResultCard: React.FC<{
  level: Level;
  x: number;
  y: number;
  opacity?: number;
  scale?: number;
  rotate?: number;
  width?: number;
}> = ({level, x, y, opacity = 1, scale = 1, rotate = 0, width = 820}) => {
  const {label, color, note} = LEVELS[level];
  if (opacity <= 0) return null;
  return (
    <At x={x} y={y} opacity={opacity} scale={scale} rotate={rotate}>
      <div
        style={{
          width,
          height: 112,
          boxSizing: 'border-box',
          borderRadius: 22,
          border: `4px solid ${color}`,
          background: `linear-gradient(90deg, ${color}2E, ${color}0D 60%), ${C.bg}`,
          display: 'flex',
          alignItems: 'center',
          gap: 26,
          padding: '0 40px',
          fontFamily: FONT,
        }}
      >
        <div style={{width: 28, height: 28, borderRadius: 14, background: color, flex: 'none'}} />
        <span style={{color: C.white, fontWeight: 800, fontSize: 42, letterSpacing: '0.04em'}}>{label}</span>
        {note ? <span style={{color: C.muted, fontWeight: 600, fontSize: 34}}>{note}</span> : null}
      </div>
    </At>
  );
};
