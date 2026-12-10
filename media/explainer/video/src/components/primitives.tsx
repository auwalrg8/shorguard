import React from 'react';
import {Easing, interpolate} from 'remotion';

export const C = {
  bg: '#0B0B0D',
  ink: '#0B0B0D',
  orange: '#F7931A',
  white: '#FFFFFF',
  muted: '#8E8E98',
  dim: '#55555E',
  red: '#E5484D',
  amber: '#FFC53D',
  green: '#3DD68C',
  grey: '#A1A1AA',
};

export const FONT = 'Inter, sans-serif';
export const MONO = '"JetBrains Mono", monospace';

const EASE = Easing.bezier(0.33, 0, 0.2, 1);
const clamp = {extrapolateLeft: 'clamp', extrapolateRight: 'clamp'} as const;

/** 0 → 1 between frame `start` and `start + dur`, eased. */
export const prog = (f: number, start: number, dur: number, easing = EASE) =>
  dur <= 0 ? (f >= start ? 1 : 0) : interpolate(f, [start, start + dur], [0, 1], {...clamp, easing});

export const lerp = (a: number, b: number, t: number) => a + (b - a) * t;

/** A single soft bump: 0 → 1 → 0 starting at `at`. */
export const bump = (f: number, at: number, up = 12, down = 36) =>
  interpolate(f, [at, at + up, at + up + down], [0, 1, 0], clamp);

/** Full-stage SVG (1080 × 1080 coordinate space). */
export const Svg: React.FC<{children: React.ReactNode}> = ({children}) => (
  <svg
    viewBox="0 0 1080 1080"
    width={1080}
    height={1080}
    style={{position: 'absolute', left: 0, top: 0, overflow: 'visible'}}
  >
    {children}
  </svg>
);

/** A stroked path that draws on as `p` goes from 0 to 1. */
export const DrawPath: React.FC<{
  d: string;
  p?: number;
  color?: string;
  w?: number;
  fill?: string;
  opacity?: number;
  dotted?: boolean;
}> = ({d, p = 1, color = C.orange, w = 6, fill = 'none', opacity = 1, dotted}) => {
  if (p <= 0) return null;
  const dash = dotted ? {strokeDasharray: '0.001 0.035', opacity: opacity * Math.min(1, p * 4)} : {
    strokeDasharray: '1 1',
    strokeDashoffset: 1 - p,
    opacity,
  };
  return (
    <path
      d={d}
      pathLength={1}
      stroke={color}
      strokeWidth={w}
      fill={fill}
      strokeLinecap="round"
      strokeLinejoin="round"
      {...dash}
    />
  );
};

/**
 * SVG text. `chars` types the text on: hidden characters keep their space, so the
 * layout doesn't shift while it types.
 */
export const T: React.FC<{
  x: number;
  y: number;
  children: string;
  size?: number;
  weight?: number;
  color?: string;
  anchor?: 'start' | 'middle' | 'end';
  spacing?: number;
  opacity?: number;
  mono?: boolean;
  chars?: number;
}> = ({x, y, children, size = 36, weight = 800, color = C.white, anchor = 'middle', spacing = 0.06, opacity = 1, mono, chars}) => {
  if (opacity <= 0) return null;
  const n = chars === undefined ? children.length : Math.max(0, Math.floor(chars));
  return (
    <text
      x={x}
      y={y}
      fill={color}
      fontFamily={mono ? MONO : FONT}
      fontWeight={weight}
      fontSize={size}
      textAnchor={anchor}
      letterSpacing={`${spacing}em`}
      opacity={opacity}
    >
      <tspan>{children.slice(0, n)}</tspan>
      {n < children.length ? <tspan fillOpacity={0}>{children.slice(n)}</tspan> : null}
    </text>
  );
};

/** Characters typed so far, at `cps` characters per second (60 fps). */
export const typed = (f: number, start: number, cps = 30) => Math.max(0, ((f - start) * cps) / 60);

/** HTML wrapper positioned in stage coordinates, centred on (x, y). */
export const At: React.FC<{
  x: number;
  y: number;
  children: React.ReactNode;
  opacity?: number;
  scale?: number;
  rotate?: number;
  style?: React.CSSProperties;
}> = ({x, y, children, opacity = 1, scale = 1, rotate = 0, style}) => (
  <div
    style={{
      position: 'absolute',
      left: x,
      top: y,
      transform: `translate(-50%, -50%) scale(${scale}) rotate(${rotate}deg)`,
      opacity,
      ...style,
    }}
  >
    {children}
  </div>
);
