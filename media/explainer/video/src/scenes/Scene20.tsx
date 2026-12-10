import React from 'react';
import {useCurrentFrame} from 'remotion';
import {StepHeader} from '../components/Icons';
import {lerp, prog, Svg} from '../components/primitives';
import {ResultCard} from '../components/ResultCard';
import {CARD_SLOTS, LEVEL_ORDER} from './shared';
import type {SceneProps} from './types';

// Step 4: the report's four levels fan out from a stack.
export const Scene20: React.FC<SceneProps> = ({cue}) => {
  const f = useCurrentFrame();
  const four = cue('Four');
  const report = cue('report');
  const levels = cue('four levels');
  return (
    <>
      <Svg>
        <StepHeader n={4} title="WRITES A REPORT" p={prog(f, four - 10, 25)} />
      </Svg>
      {LEVEL_ORDER.map((level, i) => {
        const t = prog(f, levels - 24 + i * 8, 36);
        return (
          <ResultCard
            key={level}
            level={level}
            x={540}
            y={lerp(520 + i * 8, CARD_SLOTS[i], t)}
            rotate={lerp(-4 + i * 2.5, 0, t)}
            opacity={prog(f, report - 10 + i * 3, 18)}
          />
        );
      })}
    </>
  );
};
