import React from 'react';
import {useCurrentFrame} from 'remotion';
import {Beam, QuantumChip} from '../components/Icons';
import {Padlock} from '../components/Padlock';
import {bump, C, prog, Svg, T} from '../components/primitives';
import {CHIP} from './Scene03';
import type {SceneProps} from './types';

// The beam stops at a padlock whose keyhole is covered by a hash grid: nothing to see.
export const Scene04: React.FC<SceneProps> = ({cue}) => {
  const f = useCurrentFrame();
  const see = cue('needs to see');
  const lock = {x: 700, y: 700, s: 1.3};
  const hitX = lock.x - 46 * lock.s;
  const hitY = lock.y + 32 * lock.s;
  const reach = prog(f, 0, 45);
  const fade = 1 - prog(f, see + 10, 40);
  const flash = bump(f, 40, 6, 34);
  return (
    <Svg>
      <QuantumChip x={CHIP.x} y={CHIP.y} />
      <T x={CHIP.x} y={CHIP.y + 175} size={32} color={C.orange}>
        {"SHOR'S ALGORITHM"}
      </T>
      <Padlock x={lock.x} y={lock.y} s={lock.s} color={C.white} hash={{p: 1}} />
      <Beam x1={CHIP.x + 90} y1={CHIP.y + 70} x2={hitX} y2={hitY} p={reach} f={f} opacity={fade} />
      <circle cx={hitX} cy={hitY} r={20 + 40 * flash} fill="none" stroke={C.orange} strokeWidth={4} opacity={flash} />
    </Svg>
  );
};
