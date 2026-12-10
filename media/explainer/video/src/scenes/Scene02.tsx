import React from 'react';
import {useCurrentFrame} from 'remotion';
import {Padlock} from '../components/Padlock';
import {bump, C, prog, Svg, T} from '../components/primitives';
import type {SceneProps} from './types';

// One old padlock gets a key taped to its side: its public key is visible.
export const Scene02: React.FC<SceneProps> = ({cue}) => {
  const f = useCurrentFrame();
  const pk = cue('public key');
  const vis = cue('visible');
  return (
    <Svg>
      <Padlock
        x={460}
        y={560}
        s={1.9}
        color={C.white}
        taped={{p: prog(f, pk - 30, 35), tape: prog(f, pk, 25), glow: bump(f, vis, 12, 40)}}
      />
      <T x={460} y={840} size={30} color={C.muted}>
        OLD ADDRESS
      </T>
      <T x={790} y={440} size={34} color={C.orange} opacity={prog(f, vis - 6, 20)}>
        PUBLIC KEY
      </T>
    </Svg>
  );
};
