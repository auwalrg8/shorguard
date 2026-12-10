import React from 'react';
import {useCurrentFrame} from 'remotion';
import {Cross, MovingCoin, Vault} from '../components/Icons';
import {C, prog, Svg, T} from '../components/primitives';
import {TapedKey} from '../components/TapedKey';
import type {SceneProps} from './types';

// What Shorguard is not: it doesn't move coins, hold coins, or ask for a private key.
export const Scene25: React.FC<SceneProps> = ({cue}) => {
  const f = useCurrentFrame();
  const at = [cue("doesn't move"), cue('hold'), cue('private key')];
  const labels = ['MOVE COINS', 'HOLD COINS', 'PRIVATE KEY'];
  const xs = [180, 540, 900];
  const y = 500;
  const p = (i: number) => prog(f, i * 8, 30);
  return (
    <Svg>
      <MovingCoin x={xs[0] - 30} y={y} p={p(0)} />
      <Vault x={xs[1]} y={y} p={p(1)} />
      <g transform={`translate(${xs[2] - 62 * 1.3} ${y}) scale(1.3)`}>
        <TapedKey p={p(2)} tape={0} s={1.3} color={C.white} />
      </g>
      {labels.map((l, i) => (
        <T key={l} x={xs[i]} y={690} size={30} opacity={p(i)}>
          {l}
        </T>
      ))}
      {at.map((c, i) => (
        <Cross key={i} x={xs[i]} y={y} r={95} p={prog(f, c - 6, 24)} />
      ))}
    </Svg>
  );
};
