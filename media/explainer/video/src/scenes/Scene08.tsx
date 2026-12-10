import React from 'react';
import {useCurrentFrame} from 'remotion';
import {Padlock} from '../components/Padlock';
import {bump, C, DrawPath, lerp, prog, Svg, T} from '../components/primitives';
import {DAY_ONE, DAY_ONE_UP_S, DAY_ONE_UP_Y, HIDDEN, HIDDEN_BIG, labelY} from './shared';
import type {SceneProps} from './types';

export const SPEND_ARROW = 'M90 520 H320 M290 494 L320 520 L290 546';

// A spend pulls the hash grid away and the key appears.
export const Scene08: React.FC<SceneProps> = ({cue}) => {
  const f = useCurrentFrame();
  const spend = cue('Spending');
  const reveal = cue('reveals');
  const t = prog(f, 0, 40);
  const x = lerp(HIDDEN.x, HIDDEN_BIG.x, t);
  const y = lerp(HIDDEN.y, HIDDEN_BIG.y, t);
  const s = lerp(HIDDEN.s, HIDDEN_BIG.s, t);
  const gone = 1 - prog(f, 0, 20);
  return (
    <Svg>
      {DAY_ONE.map((l) => (
        <g key={l.label} opacity={gone}>
          <Padlock x={l.x} y={DAY_ONE_UP_Y} s={DAY_ONE_UP_S} taped={{p: 1, tape: 1}} />
          <T x={l.x} y={labelY(DAY_ONE_UP_Y, DAY_ONE_UP_S)} size={30} color={C.orange}>
            {l.label}
          </T>
        </g>
      ))}
      <Padlock
        x={x}
        y={y}
        s={s}
        hash={{p: 1, dx: prog(f, reveal - 6, 30) * 170, opacity: 1 - prog(f, reveal, 28)}}
        taped={{p: prog(f, reveal + 4, 30), tape: prog(f, reveal + 22, 20), glow: bump(f, reveal + 30, 12, 40)}}
      />
      <T x={x} y={labelY(y, s)} size={36} color={C.orange}>
        {HIDDEN.label}
      </T>
      <DrawPath d={SPEND_ARROW} p={prog(f, spend - 8, 30)} color={C.white} w={8} />
      <T x={200} y={480} size={34} color={C.orange} opacity={prog(f, spend - 4, 20)}>
        SPEND
      </T>
    </Svg>
  );
};
