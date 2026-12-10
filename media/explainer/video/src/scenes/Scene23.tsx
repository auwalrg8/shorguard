import React from 'react';
import {useCurrentFrame} from 'remotion';
import {Padlock} from '../components/Padlock';
import {C, prog, Svg, T} from '../components/primitives';
import type {SceneProps} from './types';

// Close-up: the fresh lock's hash grid closes over the keyhole.
export const Scene23: React.FC<SceneProps> = ({cue}) => {
  const f = useCurrentFrame();
  const hides = cue('hides the key');
  const g = prog(f, hides - 16, 40);
  return (
    <Svg>
      <Padlock x={540} y={500} s={2.3} hash={{p: g}} />
      <T x={540} y={860} size={44} color={C.orange}>
        FRESH
      </T>
      <T x={540} y={915} size={28} color={C.muted} opacity={prog(f, hides + 20, 20)}>
        KEY HIDDEN AGAIN
      </T>
    </Svg>
  );
};
