import React from 'react';
import {C, DrawPath} from './primitives';

// A line-art key, ring at the origin and shaft along +x (about 125 units long).
const RING = 'M20 0 A20 20 0 1 1 -20 0 A20 20 0 1 1 20 0 Z';
const SHAFT = 'M20 0 H104';
const TEETH = 'M80 0 V16 M94 0 V12 M104 0 V18';

export type TapedKeyProps = {
  /** Draw-on progress of the key itself. */
  p?: number;
  /** 0..1: the two strips of tape stretch across the key. 0 = a plain key. */
  tape?: number;
  /** 0..1: orange glow, for "visible" and "the computer sees it". */
  glow?: number;
  color?: string;
  /** Scale of the enclosing group, to keep line widths constant on screen. */
  s?: number;
};

/** The "exposed key": a key taped where anyone can see it. */
export const TapedKey: React.FC<TapedKeyProps> = ({p = 1, tape = 1, glow = 0, color = C.orange, s = 1}) => {
  const w = 6 / s;
  const strip = (x: number, rot: number) =>
    tape > 0 ? (
      <rect
        x={-30}
        y={-10}
        width={60}
        height={20}
        rx={2}
        fill="rgba(255,255,255,0.22)"
        stroke="rgba(255,255,255,0.9)"
        strokeWidth={2.5 / s}
        transform={`translate(${x} 0) rotate(${rot}) scale(${tape} 1)`}
      />
    ) : null;
  return (
    <g
      style={
        glow > 0
          ? {filter: `drop-shadow(0 0 ${16 * glow}px rgba(247,147,26,${0.95 * glow}))`}
          : undefined
      }
    >
      <DrawPath d={RING} p={p} color={color} w={w} />
      <DrawPath d={SHAFT} p={p} color={color} w={w} />
      <DrawPath d={TEETH} p={p} color={color} w={w} />
      {strip(2, -28)}
      {strip(70, 24)}
    </g>
  );
};
