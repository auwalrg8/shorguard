import React from 'react';
import {Easing, useCurrentFrame} from 'remotion';
import {ShieldMark, StepHeader} from '../components/Icons';
import {lerp, prog, Svg} from '../components/primitives';
import {ResultCard} from '../components/ResultCard';
import {CARD_SLOTS, LEVEL_ORDER} from './shared';
import type {SceneProps} from './types';

// When it can't tell, it says UNDETERMINED: the grey card comes forward; the shield ticks.
export const Scene21: React.FC<SceneProps> = ({cue}) => {
  const f = useCurrentFrame();
  const und = cue('undetermined');
  const never = cue('never guesses');
  const t = prog(f, und - 30, 40);
  const shield = prog(f, never - 14, 24, Easing.out(Easing.back(2)));
  return (
    <>
      <Svg>
        <g opacity={1 - t}>
          <StepHeader n={4} title="WRITES A REPORT" />
        </g>
      </Svg>
      {LEVEL_ORDER.map((level, i) =>
        level === 'UNDETERMINED' ? (
          <ResultCard key={level} level={level} x={540} y={lerp(CARD_SLOTS[i], 440, t)} scale={lerp(1, 1.12, t)} />
        ) : (
          <ResultCard key={level} level={level} x={540} y={CARD_SLOTS[i]} opacity={1 - t} />
        ),
      )}
      <Svg>
        <ShieldMark x={540} y={700} s={0.75 * lerp(0.6, 1, shield)} opacity={prog(f, never - 14, 10)} check={prog(f, never + 4, 24)} />
      </Svg>
    </>
  );
};
