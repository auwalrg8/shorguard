import React from 'react';
import {useCurrentFrame} from 'remotion';
import {Padlock} from '../components/Padlock';
import {C, prog, Svg, T} from '../components/primitives';
import type {SceneProps} from './types';

// Callback to the reference video: the new design (a stack of locks) leaves old addresses alone.
const STACK = [
  {label: 'SHRINCS', hash: true},
  {label: 'P-521', hash: false},
  {label: 'ORIGINAL CURVE', hash: false},
];

export const Scene01: React.FC<SceneProps> = ({cue}) => {
  const f = useCurrentFrame();
  const nd = cue('new design');
  const oa = cue('old addresses');
  return (
    <Svg>
      <T x={790} y={200} size={34} color={C.orange} opacity={prog(f, nd - 25, 30)}>
        NEW DESIGN
      </T>
      {STACK.map((l, i) => (
        <g key={l.label}>
          <Padlock x={660} y={380 + 230 * i} s={0.78} color={C.orange} hash={l.hash ? {p: 1} : null} />
          <T x={745} y={390 + 230 * i} size={26} anchor="start" spacing={0.04}>
            {l.label}
          </T>
        </g>
      ))}
      <T x={270} y={200} size={34} color={C.muted} opacity={prog(f, oa - 20, 30)}>
        OLD ADDRESSES
      </T>
      {[380, 610, 840].map((y, i) => (
        <Padlock key={y} x={270} y={y} s={0.78} color={C.white} opacity={0.5 * prog(f, oa - 20 + i * 10, 35)} />
      ))}
    </Svg>
  );
};
