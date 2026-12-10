import React from 'react';
import {useCurrentFrame} from 'remotion';
import {Pill, StepHeader} from '../components/Icons';
import {C, lerp, prog, Svg, T} from '../components/primitives';
import {TapedKey} from '../components/TapedKey';
import type {SceneProps} from './types';

const N = 9;
const LIT = 6;
const SIZE = 150;
const GAP = 210;
const Y = 560;

// Step 3: a chain of blocks scrolls by; one block lights up with a published key.
export const Scene19: React.FC<SceneProps> = ({cue}) => {
  const f = useCurrentFrame();
  const three = cue('Three');
  const earlier = cue('published earlier');
  const spend = cue('past spend');
  const off = lerp(GAP * LIT, 0, prog(f, 0, earlier + 10));
  const lit = prog(f, earlier, 20);
  return (
    <Svg>
      <StepHeader n={3} title="CHECKS IF IT WAS PUBLISHED" p={prog(f, three - 10, 25)} />
      <T x={540} y={410} size={26} color={C.muted} spacing={0.12}>
        CONFIRMED BLOCKS
      </T>
      {Array.from({length: N}, (_, i) => {
        const x = 540 + (i - LIT) * GAP + off;
        if (x < -200 || x > 1280) return null;
        const isLit = i === LIT;
        const stroke = isLit ? (lit > 0.5 ? C.orange : C.white) : C.white;
        return (
          <g key={i}>
            {i < N - 1 ? (
              <line x1={x + SIZE / 2} y1={Y} x2={x + GAP - SIZE / 2} y2={Y} stroke={C.dim} strokeWidth={5} />
            ) : null}
            <rect
              x={x - SIZE / 2}
              y={Y - SIZE / 2}
              width={SIZE}
              height={SIZE}
              rx={20}
              fill={isLit ? `rgba(247,147,26,${0.16 * lit})` : C.bg}
              stroke={stroke}
              strokeOpacity={isLit ? 1 : 0.55}
              strokeWidth={5}
            />
            {isLit && lit > 0 ? (
              <g transform={`translate(${x - 52} ${Y}) scale(0.85)`}>
                <TapedKey p={lit} tape={0} glow={lit * 0.6} s={0.85} />
              </g>
            ) : (
              [-30, 0, 30].map((dy) => (
                <line key={dy} x1={x - 42} y1={Y + dy} x2={x + 42} y2={Y + dy} stroke={C.dim} strokeWidth={6} strokeLinecap="round" />
              ))
            )}
          </g>
        );
      })}
      <Pill x={540} y={740} text="PAST SPEND" size={34} opacity={prog(f, spend - 6, 12)} scale={lerp(0.8, 1, prog(f, spend - 6, 20))} />
    </Svg>
  );
};
