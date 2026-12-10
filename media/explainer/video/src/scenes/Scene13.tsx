import React from 'react';
import {Easing, Img, staticFile, useCurrentFrame} from 'remotion';
import {Pill} from '../components/Icons';
import {At, C, lerp, prog, Svg} from '../components/primitives';
import type {SceneProps} from './types';

const pop = (f: number, at: number) => prog(f, at - 6, 20, Easing.out(Easing.back(2.2)));

// Orange title card: the Shorguard logo, with "open source" and "offline" badges.
export const Scene13: React.FC<SceneProps> = ({cue}) => {
  const f = useCurrentFrame();
  const os = cue('open source');
  const off = cue('offline');
  const t = prog(f, 0, 45);
  return (
    <>
      <At x={540} y={430} opacity={prog(f, 0, 25)} scale={lerp(0.86, 1, t)}>
        <Img src={staticFile('logo/shorguard-logo-c-on-orange.svg')} style={{width: 920, display: 'block'}} />
      </At>
      <Svg>
        <Pill x={330} y={720} text="OPEN SOURCE" bg={C.ink} color={C.white} size={38} opacity={prog(f, os - 6, 10)} scale={lerp(0.6, 1, pop(f, os))} />
        <Pill x={780} y={720} text="OFFLINE" bg={C.ink} color={C.white} size={38} opacity={prog(f, off - 6, 10)} scale={lerp(0.6, 1, pop(f, off))} />
      </Svg>
    </>
  );
};
