import React from 'react';
import {AbsoluteFill, Html5Audio, interpolate, Sequence, staticFile, useCurrentFrame} from 'remotion';
import {Background} from './components/Background';
import {Caption, Layout} from './components/Caption';
import {TitleCardBackground} from './components/TitleCard';
import {makeCue, TIMINGS} from './data/timeline';
import {SCENES} from './scenes';

/** Scenes draw in a 1080 × 1080 stage; it sits above the captions (portrait) or is scaled (square). */
const STAGE: Record<Layout, {left: number; top: number; scale: number}> = {
  portrait: {left: 0, top: 360, scale: 1},
  square: {left: (1080 - 1080 * 0.8) / 2, top: 18, scale: 0.8},
};

const SceneFrame: React.FC<{k: number; layout: Layout}> = ({k, layout}) => {
  const f = useCurrentFrame();
  const spec = SCENES[k];
  const t = TIMINGS[k];
  const fadeIn = t.fadeIn ? interpolate(f, [0, t.fadeIn], [0, 1], {extrapolateRight: 'clamp'}) : 1;
  const fadeOut = t.fadeOut
    ? interpolate(f, [t.duration - t.fadeOut, t.duration], [1, 0], {extrapolateLeft: 'clamp'})
    : 1;
  const opacity = Math.min(fadeIn, fadeOut);
  const cue = React.useMemo(() => makeCue(k), [k]);
  const stage = STAGE[layout];
  const {Component} = spec;
  // Title cards: the orange fill fades with the scene only where it borders a dark scene.
  const prevOrange = k > 0 && SCENES[k - 1].bg === 'orange';
  const nextOrange = k < SCENES.length - 1 && SCENES[k + 1].bg === 'orange';
  const bgOpacity = Math.min(prevOrange ? 1 : fadeIn, nextOrange ? 1 : fadeOut);
  return (
    <AbsoluteFill>
      {spec.bg === 'orange' ? <TitleCardBackground opacity={bgOpacity} /> : null}
      <div
        style={{
          position: 'absolute',
          left: stage.left,
          top: stage.top,
          width: 1080,
          height: 1080,
          transform: `scale(${stage.scale})`,
          transformOrigin: 'top left',
          opacity,
        }}
      >
        <Component cue={cue} dur={t.duration} />
      </div>
    </AbsoluteFill>
  );
};

export const Explainer: React.FC<{layout: Layout}> = ({layout}) => (
  <AbsoluteFill>
    <Background />
    {SCENES.map((s, k) => (
      <Sequence key={s.id} from={TIMINGS[k].from} durationInFrames={TIMINGS[k].duration} name={`Scene ${s.id}`}>
        <SceneFrame k={k} layout={layout} />
      </Sequence>
    ))}
    <Caption layout={layout} />
    <Html5Audio src={staticFile('audio/mix.wav')} />
  </AbsoluteFill>
);
