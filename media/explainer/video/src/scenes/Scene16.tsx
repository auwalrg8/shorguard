import React from 'react';
import {useCurrentFrame} from 'remotion';
import {lerp, prog} from '../components/primitives';
import {TitleCard} from '../components/TitleCard';
import type {SceneProps} from './types';

// Orange title card, as in the reference.
export const Scene16: React.FC<SceneProps> = () => {
  const f = useCurrentFrame();
  return <TitleCard lines={['HERE IS', 'HOW IT', 'WORKS.']} size={150} scale={lerp(0.96, 1, prog(f, 0, 40))} />;
};
