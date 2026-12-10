import React from 'react';
import {useCurrentFrame} from 'remotion';
import {C, prog, Svg, T, typed} from '../components/primitives';
import {REUSE, STAT, StatCard} from './Scene10';
import {BAR} from './shared';
import type {SceneProps} from './types';

// The exposed slice splits: the larger part is address reuse.
export const Scene11: React.FC<SceneProps> = ({cue}) => {
  const f = useCurrentFrame();
  const at = cue('address reuse');
  const gap = 18 * prog(f, at - 30, 35);
  const w1 = (BAR.w * REUSE) / 100;
  const w2 = (BAR.w * (STAT - REUSE)) / 100;
  return (
    <Svg>
      <StatCard value={STAT}>
        <rect x={BAR.x} y={BAR.y} width={w1} height={BAR.h} rx={18} fill={C.ink} />
        <rect x={BAR.x + w1 + gap} y={BAR.y} width={w2} height={BAR.h} rx={gap > 1 ? 12 : 0} fill={C.ink} opacity={1 - 0.35 * (gap / 18)} />
      </StatCard>
      <T x={BAR.x} y={BAR.y - 22} size={32} anchor="start" color={C.ink} spacing={0.05} chars={typed(f, at - 10, 30)}>
        ADDRESS REUSE
      </T>
    </Svg>
  );
};
