import React from 'react';
import {useCurrentFrame} from 'remotion';
import {Padlock} from '../components/Padlock';
import {prog, Svg} from '../components/primitives';
import {DAY_ONE, DAY_ONE_S, DAY_ONE_Y} from './shared';
import type {SceneProps} from './types';

// Two padlocks with keys taped on slide in from the bottom: visible from day one.
export const Scene05: React.FC<SceneProps> = () => {
  const f = useCurrentFrame();
  return (
    <Svg>
      {DAY_ONE.map((l, i) => {
        const t = prog(f, 6 + i * 12, 45);
        return (
          <Padlock
            key={l.label}
            x={l.x}
            y={DAY_ONE_Y + (1 - t) * 420}
            s={DAY_ONE_S}
            opacity={prog(f, 6 + i * 12, 30)}
            taped={{p: 1, tape: 1}}
          />
        );
      })}
    </Svg>
  );
};
