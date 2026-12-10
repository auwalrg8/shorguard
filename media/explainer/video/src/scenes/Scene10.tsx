import React from 'react';
import {useCurrentFrame} from 'remotion';
import {C, FONT, prog, Svg, T} from '../components/primitives';
import {BAR} from './shared';
import type {SceneProps} from './types';

export const SOURCE_LINE = 'Glassnode, Nov 2026, via Binance Research';
export const STAT = 35.4;
export const REUSE = 25.8; // percentage points of supply from address reuse (Binance Research)

/** The big number, the supply bar outline and its labels: shared by scenes 10 and 11. */
export const StatCard: React.FC<{value: number; children?: React.ReactNode}> = ({value, children}) => (
  <>
    <text
      x={540}
      y={470}
      textAnchor="middle"
      fontFamily={FONT}
      fontWeight={800}
      fontSize={220}
      fill={C.ink}
      style={{fontVariantNumeric: 'tabular-nums'}}
    >
      {`${value.toFixed(1)}%`}
    </text>
    <rect x={BAR.x} y={BAR.y} width={BAR.w} height={BAR.h} rx={18} fill="none" stroke={C.ink} strokeWidth={5} />
    {children}
    <T x={BAR.x} y={BAR.y + BAR.h + 52} size={26} anchor="start" color={C.ink} spacing={0.05}>
      EXPOSED PUBLIC KEYS
    </T>
    <T x={BAR.x + BAR.w} y={BAR.y + BAR.h + 52} size={26} anchor="end" color={C.ink} spacing={0.05} opacity={0.7}>
      ALL BITCOIN
    </T>
    <T x={540} y={880} size={28} weight={600} color={C.ink} spacing={0} opacity={0.8}>
      {SOURCE_LINE}
    </T>
  </>
);

// Orange title card: 35.4% of all bitcoin sits in outputs with exposed public keys.
export const Scene10: React.FC<SceneProps> = ({cue}) => {
  const f = useCurrentFrame();
  const at = cue('35.4 percent');
  const v = STAT * prog(f, 12, at + 18 - 12);
  return (
    <Svg>
      <StatCard value={v}>
        <rect x={BAR.x} y={BAR.y} width={(BAR.w * v) / 100} height={BAR.h} rx={18} fill={C.ink} />
      </StatCard>
    </Svg>
  );
};
