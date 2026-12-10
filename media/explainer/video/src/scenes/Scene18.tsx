import React from 'react';
import {useCurrentFrame} from 'remotion';
import {Magnifier, StepHeader} from '../components/Icons';
import {At, bump, C, lerp, MONO, prog, Svg, T} from '../components/primitives';
import {TapedKey} from '../components/TapedKey';
import {BoxCard} from './Scene17';
import type {SceneProps} from './types';

// Step 2: a magnifier finds a public key inside the output itself (P2TR: OP_1 <32-byte key>).
export const Scene18: React.FC<SceneProps> = ({cue}) => {
  const f = useCurrentFrame();
  const two = cue('Two');
  const pk = cue('public key');
  const itself = cue('itself');
  const t = prog(f, 10, pk - 4);
  const found = prog(f, pk - 8, 30);
  return (
    <>
      <At x={540} y={520} opacity={prog(f, 0, 20)}>
        <BoxCard label="OUTPUT (scriptPubKey)" w={820} h={300}>
          <div style={{fontFamily: MONO, fontSize: 38, color: C.white, marginTop: 18}}>{'OP_1 <32-byte public key>'}</div>
        </BoxCard>
      </At>
      <Svg>
        <StepHeader n={2} title="LOOKS FOR A PUBLIC KEY" p={prog(f, two - 10, 25)} />
        <g transform="translate(470 600) scale(1.4)">
          <TapedKey p={found} tape={0} glow={bump(f, pk + 20, 10, 40)} s={1.4} />
        </g>
        <Magnifier x={lerp(900, 520, t)} y={lerp(900, 600, t)} s={1 + 0.15 * bump(f, pk, 14, 40)} opacity={prog(f, 4, 20)} />
        <T x={540} y={760} size={34} color={C.orange} opacity={prog(f, itself - 8, 20)}>
          PUBLIC KEY IN THE OUTPUT
        </T>
      </Svg>
    </>
  );
};
