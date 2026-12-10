import React from 'react';
import {C, DrawPath} from './primitives';

export type HashGridProps = {
  /** 0..1: the "#" grid draws on over the keyhole (and hides it). */
  p?: number;
  /** Horizontal offset, to slide the grid away (a spend reveals the key). */
  dx?: number;
  opacity?: number;
  color?: string;
  s?: number;
};

// "#" lines around the padlock keyhole (keyhole centre is at (0, 32) in padlock units).
const LINES = ['M-10 -8 L-18 72', 'M18 -8 L10 72', 'M-38 18 H38', 'M-40 46 H36'];

/** The "hidden key": a hash grid covering the keyhole. */
export const HashGrid: React.FC<HashGridProps> = ({p = 1, dx = 0, opacity = 1, color = C.orange, s = 1}) => {
  if (p <= 0 || opacity <= 0) return null;
  return (
    <g transform={`translate(${dx} 0)`} opacity={opacity}>
      <rect x={-44} y={-12} width={88} height={88} rx={12} fill={C.bg} opacity={Math.min(1, p * 1.6)} />
      {LINES.map((d, i) => (
        <DrawPath key={i} d={d} p={Math.min(1, Math.max(0, (p - i * 0.15) / 0.55))} color={color} w={6 / s} />
      ))}
    </g>
  );
};
