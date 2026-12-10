import React from 'react';
import {useCurrentFrame} from 'remotion';
import {Beam, QuantumChip} from '../components/Icons';
import {Padlock} from '../components/Padlock';
import {C, prog, Svg, T, typed} from '../components/primitives';
import type {SceneProps} from './types';

export const CHIP = {x: 260, y: 330};

// A quantum chip running Shor's algorithm beams at the taped (visible) key.
export const Scene03: React.FC<SceneProps> = ({cue}) => {
  const f = useCurrentFrame();
  const qc = cue('quantum computer');
  const shor = cue("Shor's algorithm");
  const pk = cue('private key');
  const lock = {x: 690, y: 720, s: 1.3};
  // The taped key hangs off the lock's right side; aim the beam at its middle.
  const keyX = lock.x + 112 * lock.s;
  const keyY = lock.y + 50 * lock.s;
  const glow = prog(f, pk - 6, 20) * (0.75 + 0.25 * Math.sin(f / 7));
  return (
    <Svg>
      <QuantumChip x={CHIP.x} y={CHIP.y} p={prog(f, 0, 40)} glow={prog(f, qc, 30) * 0.6} />
      <T x={CHIP.x} y={CHIP.y + 175} size={32} color={C.orange} chars={typed(f, shor - 6, 34)}>
        {"SHOR'S ALGORITHM"}
      </T>
      <Padlock x={lock.x} y={lock.y} s={lock.s} color={C.white} taped={{p: 1, tape: 1, glow}} />
      <Beam x1={CHIP.x + 90} y1={CHIP.y + 70} x2={keyX} y2={keyY} p={prog(f, qc, 60)} f={f} />
    </Svg>
  );
};
