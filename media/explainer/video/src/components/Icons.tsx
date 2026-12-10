import React from 'react';
import {C, DrawPath, T} from './primitives';

/** A coin: an orange disc. */
export const Coin: React.FC<{x: number; y: number; s?: number; opacity?: number; color?: string}> = ({
  x,
  y,
  s = 1,
  opacity = 1,
  color = C.orange,
}) =>
  opacity <= 0 ? null : (
    <g transform={`translate(${x} ${y}) scale(${s})`} opacity={opacity}>
      <circle r={26} fill={color} />
      <circle r={16} fill="none" stroke={C.bg} strokeWidth={4} opacity={0.55} />
    </g>
  );

/** Line-art quantum chip: a package with pins and a 3 × 3 grid of qubits. */
export const QuantumChip: React.FC<{x: number; y: number; s?: number; p?: number; glow?: number}> = ({
  x,
  y,
  s = 1,
  p = 1,
  glow = 0,
}) => {
  const w = 6 / s;
  const pins: string[] = [];
  for (const k of [-54, -18, 18, 54]) {
    pins.push(`M${k} -90 V-112`, `M${k} 90 V112`, `M-90 ${k} H-112`, `M90 ${k} H112`);
  }
  const grid = [-40, 0, 40];
  return (
    <g
      transform={`translate(${x} ${y}) scale(${s})`}
      style={glow > 0 ? {filter: `drop-shadow(0 0 ${18 * glow}px rgba(247,147,26,${glow}))`} : undefined}
    >
      <path d="M-72 -90 H72 A18 18 0 0 1 90 -72 V72 A18 18 0 0 1 72 90 H-72 A18 18 0 0 1 -90 72 V-72 A18 18 0 0 1 -72 -90 Z" fill={C.bg} opacity={p > 0 ? 1 : 0} />
      <DrawPath d="M-72 -90 H72 A18 18 0 0 1 90 -72 V72 A18 18 0 0 1 72 90 H-72 A18 18 0 0 1 -90 72 V-72 A18 18 0 0 1 -72 -90 Z" p={p} color={C.white} w={w} />
      <DrawPath d={pins.join(' ')} p={p} color={C.white} w={w} />
      <DrawPath d="M-40 -40 H40 V40 H-40 Z M0 -40 V40 M-40 0 H40" p={p} color={C.orange} w={w * 0.6} opacity={0.6} />
      {grid.flatMap((gx) =>
        grid.map((gy) => <circle key={`${gx},${gy}`} cx={gx} cy={gy} r={10} fill={C.orange} opacity={p} />),
      )}
    </g>
  );
};

/** The Shorguard logo mark (option C): solid shield, padlock cut-out, check as the keyhole. */
export const ShieldMark: React.FC<{
  x: number;
  y: number;
  s?: number;
  accent?: string;
  bg?: string;
  /** Draw-on progress of the check mark. */
  check?: number;
  opacity?: number;
}> = ({x, y, s = 1, accent = C.orange, bg = C.bg, check = 1, opacity = 1}) =>
  opacity <= 0 ? null : (
    <g transform={`translate(${x} ${y}) scale(${s}) translate(-128 -128)`} opacity={opacity}>
      <path d="M128 14 L222 48 V120 C222 180 182 220 128 242 C74 220 34 180 34 120 V48 Z" fill={accent} />
      <path d="M100 120 V100 A28 28 0 0 1 156 100 V120" fill="none" stroke={bg} strokeWidth={12} strokeLinecap="round" />
      <rect x={78} y={116} width={100} height={78} rx={12} fill={bg} />
      <DrawPath d="M106 156 L122 172 L152 140" p={check} color={accent} w={11} />
    </g>
  );

/** Magnifying glass, lens centred on (x, y). */
export const Magnifier: React.FC<{x: number; y: number; s?: number; opacity?: number}> = ({x, y, s = 1, opacity = 1}) =>
  opacity <= 0 ? null : (
    <g transform={`translate(${x} ${y}) scale(${s})`} opacity={opacity}>
      <circle r={86} fill="rgba(247,147,26,0.08)" stroke={C.white} strokeWidth={8 / s} />
      <path d="M62 62 L124 124" stroke={C.white} strokeWidth={18 / s} strokeLinecap="round" />
    </g>
  );

/** A large question mark, drawn on. */
export const QuestionMark: React.FC<{x: number; y: number; s?: number; p?: number}> = ({x, y, s = 1, p = 1}) => (
  <g transform={`translate(${x} ${y}) scale(${s})`}>
    <DrawPath d="M-55 -50 C-55 -118 55 -118 55 -50 C55 -8 0 -2 0 44 V58" p={p} color={C.orange} w={16 / s} />
    <circle cx={0} cy={104} r={11} fill={C.orange} opacity={Math.max(0, (p - 0.8) * 5)} />
  </g>
);

/** A vault: square door with a dial. */
export const Vault: React.FC<{x: number; y: number; s?: number; p?: number}> = ({x, y, s = 1, p = 1}) => (
  <g transform={`translate(${x} ${y}) scale(${s})`}>
    <DrawPath d="M-72 -80 H72 A12 12 0 0 1 84 -68 V68 A12 12 0 0 1 72 80 H-72 A12 12 0 0 1 -84 68 V-68 A12 12 0 0 1 -72 -80 Z" p={p} color={C.white} w={6 / s} />
    <DrawPath d="M36 0 A36 36 0 1 1 -36 0 A36 36 0 1 1 36 0 Z" p={p} color={C.white} w={6 / s} />
    <DrawPath d="M0 -20 V20 M-20 0 H20" p={p} color={C.white} w={6 / s} />
    <DrawPath d="M-56 80 V96 M56 80 V96" p={p} color={C.white} w={6 / s} />
  </g>
);

/** A coin with a "moving" arrow. */
export const MovingCoin: React.FC<{x: number; y: number; s?: number; p?: number}> = ({x, y, s = 1, p = 1}) => (
  <g transform={`translate(${x} ${y}) scale(${s})`}>
    <Coin x={-34} y={0} s={1.5} opacity={p} />
    <DrawPath d="M18 0 H96 M72 -24 L96 0 L72 24" p={p} color={C.white} w={6 / s} />
  </g>
);

/** An energy beam from (x1, y1) that has reached fraction `p` of the way to (x2, y2). */
export const Beam: React.FC<{
  x1: number;
  y1: number;
  x2: number;
  y2: number;
  p: number;
  f: number;
  opacity?: number;
}> = ({x1, y1, x2, y2, p, f, opacity = 1}) => {
  if (p <= 0 || opacity <= 0) return null;
  const x = x1 + (x2 - x1) * p;
  const y = y1 + (y2 - y1) * p;
  return (
    <g opacity={opacity}>
      <line x1={x1} y1={y1} x2={x} y2={y} stroke="rgba(247,147,26,0.22)" strokeWidth={26} strokeLinecap="round" />
      <line
        x1={x1}
        y1={y1}
        x2={x}
        y2={y}
        stroke={C.orange}
        strokeWidth={5}
        strokeLinecap="round"
        strokeDasharray="18 12"
        strokeDashoffset={-f * 3}
      />
      <circle cx={x} cy={y} r={11} fill={C.orange} />
    </g>
  );
};

/** A crossing-out X drawn over an icon. */
export const Cross: React.FC<{x: number; y: number; r?: number; p?: number; color?: string}> = ({
  x,
  y,
  r = 110,
  p = 1,
  color = C.orange,
}) => (
  <g transform={`translate(${x} ${y})`}>
    <DrawPath d={`M${-r} ${-r} L${r} ${r}`} p={Math.min(1, p * 2)} color={color} w={12} />
    <DrawPath d={`M${r} ${-r} L${-r} ${r}`} p={Math.max(0, p * 2 - 1)} color={color} w={12} />
  </g>
);

/** Step number in an orange disc, with a title. */
export const StepHeader: React.FC<{n: number; title: string; p?: number; y?: number}> = ({n, title, p = 1, y = 150}) =>
  p <= 0 ? null : (
    <g opacity={Math.min(1, p * 1.5)}>
      <g transform={`translate(120 ${y}) scale(${0.6 + 0.4 * p})`}>
        <circle r={52} fill={C.orange} />
        <T x={0} y={22} size={64} color={C.ink} spacing={0}>
          {String(n)}
        </T>
      </g>
      <T x={200} y={y + 15} size={42} anchor="start" chars={title.length * Math.min(1, p * 1.4)}>
        {title}
      </T>
    </g>
  );

/** Small rounded label "pill" in SVG. */
export const Pill: React.FC<{
  x: number;
  y: number;
  text: string;
  size?: number;
  bg?: string;
  color?: string;
  opacity?: number;
  scale?: number;
}> = ({x, y, text, size = 36, bg = C.orange, color = C.ink, opacity = 1, scale = 1}) => {
  if (opacity <= 0) return null;
  const w = text.length * size * 0.72 + size * 1.4;
  const h = size * 1.9;
  return (
    <g transform={`translate(${x} ${y}) scale(${scale})`} opacity={opacity}>
      <rect x={-w / 2} y={-h / 2} width={w} height={h} rx={h / 2} fill={bg} />
      <T x={0} y={size * 0.36} size={size} color={color} spacing={0.08}>
        {text}
      </T>
    </g>
  );
};
