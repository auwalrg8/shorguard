import React from 'react';
import {HashGrid, HashGridProps} from './HashGrid';
import {C, DrawPath} from './primitives';
import {TapedKey, TapedKeyProps} from './TapedKey';

// Padlock in its own units, centred on the body: body 160 × 130, shackle up to y = -110.
const BODY =
  'M-62 -20 H62 A18 18 0 0 1 80 -2 V92 A18 18 0 0 1 62 110 H-62 A18 18 0 0 1 -80 92 V-2 A18 18 0 0 1 -62 -20 Z';
const SHACKLE = 'M-48 -20 V-62 A48 48 0 0 1 48 -62 V-20';
const KEYHOLE = 'M-13 32 A13 13 0 1 1 13 32 A13 13 0 1 1 -13 32 Z M0 45 V70';

export type PadlockProps = {
  x: number;
  y: number;
  s?: number;
  color?: string;
  /** Draw-on progress of the outline. */
  p?: number;
  opacity?: number;
  keyhole?: boolean;
  /** Dotted outline: a lock that doesn't exist yet. */
  dotted?: boolean;
  /** Hash grid over the keyhole (the key is hidden behind a hash). */
  hash?: HashGridProps | null;
  /** A key taped to the side (the key is visible to anyone). */
  taped?: TapedKeyProps | null;
  children?: React.ReactNode;
};

/** Line-art padlock: the address. Its key can be taped to the side or hidden by a hash grid. */
export const Padlock: React.FC<PadlockProps> = ({
  x,
  y,
  s = 1,
  color = C.white,
  p = 1,
  opacity = 1,
  keyhole = true,
  dotted,
  hash,
  taped,
  children,
}) => {
  if (opacity <= 0) return null;
  const w = (s > 1.6 ? 7 : 6) / s;
  return (
    <g transform={`translate(${x} ${y}) scale(${s})`} opacity={opacity}>
      {!dotted && p > 0 ? <path d={BODY} fill={C.bg} /> : null}
      <DrawPath d={SHACKLE} p={p} color={color} w={w} dotted={dotted} />
      <DrawPath d={BODY} p={p} color={color} w={w} dotted={dotted} />
      {keyhole ? <DrawPath d={KEYHOLE} p={p} color={color} w={w} dotted={dotted} /> : null}
      {hash ? <HashGrid s={s} {...hash} /> : null}
      {taped ? (
        <g transform="translate(112 -4) rotate(90)">
          <TapedKey s={s} {...taped} />
        </g>
      ) : null}
      {children}
    </g>
  );
};
