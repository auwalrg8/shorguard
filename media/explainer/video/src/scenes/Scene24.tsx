import React from 'react';
import {useCurrentFrame} from 'remotion';
import {Padlock} from '../components/Padlock';
import {C, DrawPath, prog, Svg, T} from '../components/primitives';
import type {SceneProps} from './types';

// A fresh address is not quantum-safe. A dotted future lock: no quantum-safe type is live yet.
export const Scene24: React.FC<SceneProps> = ({cue}) => {
  const f = useCurrentFrame();
  const notSafe = cue("doesn't");
  const none = cue('No quantum-safe');
  const when = cue('When one is');
  const future = prog(f, none - 10, 30) * (0.7 + 0.3 * Math.sin(f / 14));
  const arrow = prog(f, when - 6, 30);
  return (
    <Svg>
      <Padlock x={300} y={540} s={1.2} hash={{p: 1}} />
      <T x={300} y={750} size={36} color={C.orange}>
        FRESH
      </T>
      <T x={300} y={798} size={24} color={C.muted} opacity={prog(f, notSafe - 4, 20)}>
        NOT QUANTUM-SAFE
      </T>
      <Padlock x={780} y={540} s={1.2} dotted opacity={future} />
      <T x={780} y={750} size={32} opacity={prog(f, none, 20)}>
        QUANTUM-SAFE
      </T>
      <T x={780} y={798} size={24} color={C.orange} opacity={prog(f, none + 10, 20)}>
        (NOT LIVE YET)
      </T>
      <g opacity={arrow}>
        <DrawPath d="M420 540 H650" dotted color={C.white} w={8} />
        <DrawPath d="M626 516 L650 540 L626 564" color={C.white} w={7} />
      </g>
    </Svg>
  );
};
