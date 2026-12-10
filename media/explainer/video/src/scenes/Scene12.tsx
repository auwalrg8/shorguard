import React from 'react';
import {useCurrentFrame} from 'remotion';
import {QuestionMark} from '../components/Icons';
import {Padlock} from '../components/Padlock';
import {prog, Svg} from '../components/primitives';
import type {SceneProps} from './types';

// A question mark over a row of mixed locks: which coins are exposed?
const ROW: ('taped' | 'hash')[] = ['taped', 'hash', 'hash', 'taped'];

export const Scene12: React.FC<SceneProps> = () => {
  const f = useCurrentFrame();
  return (
    <Svg>
      <QuestionMark x={540} y={330} s={1.4} p={prog(f, 4, 45)} />
      {ROW.map((kind, i) => (
        <Padlock
          key={i}
          x={170 + i * 240}
          y={680}
          s={0.8}
          opacity={prog(f, 6 + i * 6, 25)}
          taped={kind === 'taped' ? {p: 1, tape: 1} : null}
          hash={kind === 'hash' ? {p: 1} : null}
        />
      ))}
    </Svg>
  );
};
