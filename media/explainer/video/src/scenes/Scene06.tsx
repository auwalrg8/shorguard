import React from 'react';
import {useCurrentFrame} from 'remotion';
import {Padlock} from '../components/Padlock';
import {C, Svg, T, typed} from '../components/primitives';
import {DAY_ONE, DAY_ONE_S, DAY_ONE_Y, labelY} from './shared';
import type {SceneProps} from './types';

// Labels type on under the two locks: P2PK and Taproot.
export const Scene06: React.FC<SceneProps> = ({cue}) => {
  const f = useCurrentFrame();
  const at = [cue('pay-to-public-key'), cue('Taproot')];
  return (
    <Svg>
      {DAY_ONE.map((l, i) => (
        <g key={l.label}>
          <Padlock x={l.x} y={DAY_ONE_Y} s={DAY_ONE_S} taped={{p: 1, tape: 1}} />
          <T x={l.x} y={labelY(DAY_ONE_Y, DAY_ONE_S)} size={36} color={C.orange} chars={typed(f, at[i] - 6, 30)}>
            {l.label}
          </T>
        </g>
      ))}
    </Svg>
  );
};
