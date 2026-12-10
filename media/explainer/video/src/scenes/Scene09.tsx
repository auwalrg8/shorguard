import React from 'react';
import {Easing, useCurrentFrame} from 'remotion';
import {Coin, Pill} from '../components/Icons';
import {Padlock} from '../components/Padlock';
import {C, DrawPath, lerp, prog, Svg, T} from '../components/primitives';
import {SPEND_ARROW} from './Scene08';
import {HIDDEN, HIDDEN_BIG, labelY} from './shared';
import type {SceneProps} from './types';

// More coins drop into the same, now-revealed lock: they are exposed too.
export const Scene09: React.FC<SceneProps> = ({cue}) => {
  const f = useCurrentFrame();
  const same = cue('same address');
  const exposed = cue('exposed');
  const out = 1 - prog(f, 0, 18);
  const y = lerp(HIDDEN_BIG.y, 600, prog(f, 0, 30));
  const s = HIDDEN_BIG.s;
  const landY = y + 88 * s;
  return (
    <Svg>
      <g opacity={out}>
        <DrawPath d={SPEND_ARROW} color={C.white} w={8} />
        <T x={200} y={480} size={34} color={C.orange}>
          SPEND
        </T>
        <T x={HIDDEN_BIG.x} y={labelY(HIDDEN_BIG.y, s)} size={36} color={C.orange}>
          {HIDDEN.label}
        </T>
      </g>
      <T x={540} y={190} size={38} color={C.orange} opacity={prog(f, same - 10, 24)}>
        SAME ADDRESS
      </T>
      <Padlock x={HIDDEN_BIG.x} y={y} s={s} taped={{p: 1, tape: 1}} />
      {[0, 1, 2, 3].map((i) => {
        const t = prog(f, same + i * 14, 30, Easing.in(Easing.quad));
        if (t <= 0) return null;
        return <Coin key={i} x={480 + i * 40} y={lerp(120, landY, t)} s={0.72} opacity={Math.min(1, t * 4)} />;
      })}
      <Pill
        x={540}
        y={labelY(y, s)}
        text="EXPOSED"
        bg={C.red}
        color={C.white}
        size={34}
        opacity={prog(f, exposed - 4, 14)}
        scale={lerp(0.8, 1, prog(f, exposed - 4, 20, Easing.out(Easing.back(2))))}
      />
    </Svg>
  );
};
