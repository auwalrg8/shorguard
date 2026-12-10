import React from 'react';
import {AbsoluteFill, useCurrentFrame} from 'remotion';
import {C} from './primitives';

/** Near-black background with faint repeated padlock outlines, drifting very slowly. */
export const Background: React.FC = () => {
  const f = useCurrentFrame();
  const drift = (f * 0.12) % 140;
  return (
    <AbsoluteFill style={{background: C.bg}}>
      <svg width="100%" height="100%">
        <defs>
          <pattern
            id="locks"
            width={140}
            height={140}
            patternUnits="userSpaceOnUse"
            patternTransform={`translate(${drift} ${drift * 0.5})`}
          >
            <g fill="none" stroke="#FFFFFF" strokeOpacity={0.045} strokeWidth={3}>
              <path d="M52 66 V54 a18 18 0 0 1 36 0 V66" />
              <rect x={42} y={64} width={56} height={44} rx={8} />
            </g>
          </pattern>
          <radialGradient id="vignette" cx="50%" cy="45%" r="75%">
            <stop offset="55%" stopColor={C.bg} stopOpacity={0} />
            <stop offset="100%" stopColor="#000000" stopOpacity={0.65} />
          </radialGradient>
        </defs>
        <rect width="100%" height="100%" fill="url(#locks)" />
        <rect width="100%" height="100%" fill="url(#vignette)" />
      </svg>
    </AbsoluteFill>
  );
};
