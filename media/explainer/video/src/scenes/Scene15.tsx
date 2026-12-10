import React from 'react';
import {useCurrentFrame} from 'remotion';
import {C, prog} from '../components/primitives';
import {TerminalCard} from '../components/TerminalCard';
import {CLI_COMMAND, CLI_LINES, LEVEL_LINE, REASON_LINE} from '../data/cli';
import {TERM} from './shared';
import type {SceneProps} from './types';

// The real report prints line by line; the level and the reason light up as they're named.
export const Scene15: React.FC<SceneProps> = ({cue}) => {
  const f = useCurrentFrame();
  const exposed = cue('exposed');
  const why = cue('why');
  const shown = Math.max(0, Math.min(CLI_LINES.length, Math.floor((f - 4) / 3) + 1));
  return (
    <TerminalCard
      {...TERM}
      command={CLI_COMMAND}
      typed={CLI_COMMAND.length}
      lines={CLI_LINES}
      shown={shown}
      highlights={[
        {line: LEVEL_LINE, color: C.red, opacity: prog(f, exposed - 4, 14)},
        {line: REASON_LINE, color: C.orange, opacity: prog(f, why - 4, 14)},
      ]}
    />
  );
};
