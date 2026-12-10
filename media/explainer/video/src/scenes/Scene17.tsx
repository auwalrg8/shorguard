import React from 'react';
import {Easing, useCurrentFrame} from 'remotion';
import {Pill, ShieldMark, StepHeader} from '../components/Icons';
import {At, bump, C, FONT, lerp, MONO, prog, Svg, T} from '../components/primitives';
import {CLI_ADDRESS} from '../data/cli';
import type {SceneProps} from './types';

/** A rounded card with a small caption, used for the address and output boxes. */
export const BoxCard: React.FC<{label: string; w: number; h: number; children: React.ReactNode; border?: string}> = ({
  label,
  w,
  h,
  children,
  border = 'rgba(255,255,255,0.45)',
}) => (
  <div
    style={{
      width: w,
      height: h,
      boxSizing: 'border-box',
      borderRadius: 24,
      border: `3px solid ${border}`,
      background: '#121216',
      padding: '26px 36px',
      position: 'relative',
    }}
  >
    <div style={{fontFamily: FONT, fontWeight: 700, fontSize: 24, color: C.muted, letterSpacing: '0.1em'}}>{label}</div>
    {children}
  </div>
);

const half = Math.ceil(CLI_ADDRESS.length / 2);

// Step 1: a scanner sweeps the address and tags its output type.
export const Scene17: React.FC<SceneProps> = ({cue}) => {
  const f = useCurrentFrame();
  const one = cue('One');
  const reads = cue('reads');
  const kind = cue('kind of output');
  const scan = prog(f, reads - 10, 70, Easing.inOut(Easing.sin));
  const scanY = lerp(400, 640, scan);
  const scanOn = Math.min(prog(f, reads - 14, 8), 1 - prog(f, reads + 64, 12));
  const tag = prog(f, kind + 4, 22, Easing.out(Easing.back(2)));
  return (
    <>
      <At x={540} y={520} opacity={prog(f, 0, 20)}>
        <BoxCard label="ADDRESS" w={820} h={240}>
          <div style={{fontFamily: MONO, fontSize: 36, color: C.white, marginTop: 18, lineHeight: 1.35}}>
            {CLI_ADDRESS.slice(0, half)}
            <br />
            {CLI_ADDRESS.slice(half)}
          </div>
        </BoxCard>
      </At>
      <Svg>
        <StepHeader n={1} title="READS THE OUTPUT TYPE" p={prog(f, one - 10, 25)} />
        <g opacity={scanOn}>
          <rect x={130} y={scanY - 60} width={820} height={60} fill="url(#scanGlow)" />
          <line x1={110} y1={scanY} x2={970} y2={scanY} stroke={C.orange} strokeWidth={5} />
          <ShieldMark x={80} y={scanY} s={0.28} />
        </g>
        <defs>
          <linearGradient id="scanGlow" x1="0" y1="0" x2="0" y2="1">
            <stop offset="0" stopColor={C.orange} stopOpacity={0} />
            <stop offset="1" stopColor={C.orange} stopOpacity={0.28} />
          </linearGradient>
        </defs>
        <Pill x={540} y={760} text="P2TR" size={44} opacity={prog(f, kind + 4, 10)} scale={lerp(0.6, 1, tag) * (1 + 0.06 * bump(f, kind + 20, 8, 20))} />
        <T x={540} y={850} size={28} color={C.muted} opacity={prog(f, kind + 16, 20)}>
          TAPROOT
        </T>
      </Svg>
    </>
  );
};
