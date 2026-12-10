import React from 'react';
import {useCurrentFrame} from 'remotion';
import {Coin} from '../components/Icons';
import {Padlock} from '../components/Padlock';
import {C, lerp, prog, Svg, T} from '../components/primitives';
import type {SceneProps} from './types';

export const OLD = {x: 270, y: 560, s: 1.2};
export const FRESH = {x: 810, y: 560, s: 1.2};

// Coins move from a lock with a taped key into a fresh lock whose keyhole is hash-covered.
export const Scene22: React.FC<SceneProps> = ({cue}) => {
  const f = useCurrentFrame();
  const move = cue('move');
  const fresh = cue('fresh address');
  const never = cue('never spent');
  return (
    <Svg>
      <Padlock {...OLD} taped={{p: 1, tape: 1}} />
      <T x={OLD.x} y={780} size={26} color={C.muted}>
        KEY ALREADY PUBLIC
      </T>
      <Padlock {...FRESH} opacity={prog(f, 8, 30)} hash={{p: 1}} />
      <T x={FRESH.x} y={780} size={40} color={C.orange} opacity={prog(f, fresh - 6, 20)}>
        FRESH
      </T>
      <T x={FRESH.x} y={830} size={24} color={C.muted} opacity={prog(f, never - 6, 20)}>
        NEVER SPENT FROM
      </T>
      {[-1, 0, 1].map((k, i) => {
        const t = prog(f, move + i * 12, 55);
        const x = lerp(OLD.x + k * 40, FRESH.x + k * 40, t);
        // Coins rest low in the lock body, below the keyhole / hash grid.
        const y = 680 - Math.sin(Math.PI * t) * 300;
        return <Coin key={k} x={x} y={y} s={0.7} />;
      })}
    </Svg>
  );
};
