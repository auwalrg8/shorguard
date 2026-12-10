import React from 'react';
import {AbsoluteFill} from 'remotion';
import {C, FONT} from './primitives';

/** Full-frame orange background used behind title cards (drawn outside the stage). */
export const TitleCardBackground: React.FC<{opacity: number}> = ({opacity}) => (
  <AbsoluteFill style={{background: C.orange, opacity}} />
);

/** Big dark title text, centred on the stage. Lines are given as an array. */
export const TitleCard: React.FC<{
  lines: string[];
  size?: number;
  y?: number;
  opacity?: number;
  scale?: number;
}> = ({lines, size = 132, y = 540, opacity = 1, scale = 1}) => (
  <div
    style={{
      position: 'absolute',
      left: 0,
      width: 1080,
      top: y,
      transform: `translateY(-50%) scale(${scale})`,
      textAlign: 'center',
      fontFamily: FONT,
      fontWeight: 800,
      fontSize: size,
      lineHeight: 1.02,
      letterSpacing: '0.01em',
      color: C.ink,
      opacity,
    }}
  >
    {lines.map((l) => (
      <div key={l}>{l}</div>
    ))}
  </div>
);
