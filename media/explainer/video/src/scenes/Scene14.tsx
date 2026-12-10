import React from 'react';
import {useCurrentFrame} from 'remotion';
import {At, C, FONT, lerp, MONO, prog, typed} from '../components/primitives';
import {TerminalCard} from '../components/TerminalCard';
import {CLI_COMMAND} from '../data/cli';
import {TERM} from './shared';
import type {SceneProps} from './types';

// The three kinds of input Shorguard takes (README "Usage").
const INPUTS = [
  {title: 'ADDRESS', sub: 'bc1p…k06f6', cue: 'address', x: 190},
  {title: 'XPUB', sub: 'xpub / ypub / zpub', cue: 'extended public key', x: 540},
  {title: 'TRANSACTION', sub: 'raw hex', cue: 'transaction', x: 890},
];

export const InputCard: React.FC<{title: string; sub: string}> = ({title, sub}) => (
  <div
    style={{
      width: 300,
      height: 130,
      boxSizing: 'border-box',
      borderRadius: 18,
      border: `3px solid ${C.orange}`,
      background: '#121216',
      display: 'flex',
      flexDirection: 'column',
      alignItems: 'center',
      justifyContent: 'center',
      gap: 8,
    }}
  >
    <span style={{fontFamily: FONT, fontWeight: 800, fontSize: 34, color: C.white, letterSpacing: '0.05em'}}>{title}</span>
    <span style={{fontFamily: MONO, fontSize: 20, color: C.muted}}>{sub}</span>
  </div>
);

// Input cards flow into a terminal where `shorguard check …` is typed.
export const Scene14: React.FC<SceneProps> = ({cue}) => {
  const f = useCurrentFrame();
  const first = cue('address');
  return (
    <>
      <TerminalCard
        {...TERM}
        command={CLI_COMMAND}
        typed={typed(f, first + 30, 45)}
        lines={[]}
        shown={0}
        opacity={prog(f, 0, 20)}
        cursorOn={Math.floor(f / 30) % 2 === 0}
      />
      {INPUTS.map((c) => {
        const at = cue(c.cue);
        const fly = prog(f, at + 40, 30);
        return (
          <At key={c.title} x={c.x} y={lerp(170, 520, fly)} opacity={prog(f, at - 12, 20) * (1 - fly)} scale={lerp(1, 0.7, fly)}>
            <InputCard title={c.title} sub={c.sub} />
          </At>
        );
      })}
    </>
  );
};
