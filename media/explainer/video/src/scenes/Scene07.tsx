import React from 'react';
import {useCurrentFrame} from 'remotion';
import {Padlock} from '../components/Padlock';
import {C, lerp, prog, Svg, T, typed} from '../components/primitives';
import {DAY_ONE, DAY_ONE_S, DAY_ONE_UP_S, DAY_ONE_UP_Y, DAY_ONE_Y, HIDDEN, labelY} from './shared';
import type {SceneProps} from './types';

// The day-one locks move up; a third lock arrives with its keyhole covered by a hash grid.
export const Scene07: React.FC<SceneProps> = ({cue}) => {
  const f = useCurrentFrame();
  const hide = cue('hide');
  const hash = cue('hash');
  const t = prog(f, 0, 40);
  const y = lerp(DAY_ONE_Y, DAY_ONE_UP_Y, t);
  const s = lerp(DAY_ONE_S, DAY_ONE_UP_S, t);
  const inT = prog(f, 10, 40);
  return (
    <Svg>
      {DAY_ONE.map((l) => (
        <g key={l.label}>
          <Padlock x={l.x} y={y} s={s} taped={{p: 1, tape: 1}} />
          <T x={l.x} y={labelY(y, s)} size={lerp(36, 30, t)} color={C.orange}>
            {l.label}
          </T>
        </g>
      ))}
      <Padlock
        x={HIDDEN.x}
        y={HIDDEN.y + (1 - inT) * 200}
        s={HIDDEN.s}
        opacity={prog(f, 10, 30)}
        hash={{p: prog(f, hash - 18, 40)}}
      />
      <T x={HIDDEN.x} y={labelY(HIDDEN.y, HIDDEN.s)} size={36} color={C.orange} chars={typed(f, hide, 30)}>
        {HIDDEN.label}
      </T>
    </Svg>
  );
};
