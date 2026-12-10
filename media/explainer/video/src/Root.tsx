import React from 'react';
import {Composition} from 'remotion';
import {ContactSheet, SHEET_H, SHEET_W} from './ContactSheet';
import {Explainer} from './Explainer';
import {TIMINGS} from './data/timeline';
import {FPS, TOTAL_FRAMES} from './data/timing';
import './fonts';

export const Root: React.FC = () => (
  <>
    <Composition
      id="Explainer"
      component={Explainer}
      durationInFrames={TOTAL_FRAMES}
      fps={FPS}
      width={1080}
      height={1920}
      defaultProps={{layout: 'portrait' as const}}
    />
    <Composition
      id="ExplainerSquare"
      component={Explainer}
      durationInFrames={TOTAL_FRAMES}
      fps={FPS}
      width={1080}
      height={1080}
      defaultProps={{layout: 'square' as const}}
    />
    <Composition
      id="ContactSheet"
      component={ContactSheet}
      // As long as the video: sequences past a composition's end are not mounted, even under <Freeze>.
      durationInFrames={TOTAL_FRAMES}
      fps={FPS}
      width={SHEET_W}
      height={SHEET_H}
      defaultProps={{at: 0.85}}
    />
    {/* Scenes 1–4 only: everything before scene 5 starts. */}
    <Composition
      id="PreviewScenes1to4"
      component={Explainer}
      durationInFrames={TIMINGS[4].from}
      fps={FPS}
      width={1080}
      height={1920}
      defaultProps={{layout: 'portrait' as const}}
    />
  </>
);
