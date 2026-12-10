import React from 'react';
import {Img, staticFile, useCurrentFrame} from 'remotion';
import {At, C, FONT, lerp, prog} from '../components/primitives';
import type {SceneProps} from './types';

// Orange end card: logo, repository, makers.
export const Scene26: React.FC<SceneProps> = () => {
  const f = useCurrentFrame();
  const text: React.CSSProperties = {fontFamily: FONT, color: C.ink, whiteSpace: 'nowrap', textAlign: 'center'};
  return (
    <>
      <At x={540} y={400} opacity={prog(f, 0, 40)} scale={lerp(0.94, 1, prog(f, 0, 60))}>
        <Img src={staticFile('logo/shorguard-logo-c-on-orange.svg')} style={{width: 880, display: 'block'}} />
      </At>
      <At x={540} y={640} opacity={prog(f, 30, 40)}>
        <div style={{...text, fontWeight: 800, fontSize: 52}}>github.com/auwalrg8/shorguard</div>
      </At>
      <At x={540} y={725} opacity={prog(f, 60, 40)}>
        <div style={{...text, fontWeight: 600, fontSize: 40}}>From the makers of Sabi Wallet</div>
      </At>
      {/* The Sabi wordmark is a small PNG (170 × 80) with white text and an orange badge, so it
          sits on a dark panel and is drawn at 1.5× at most to stay sharp. */}
      <At x={540} y={860} opacity={prog(f, 80, 40)}>
        <div style={{background: C.ink, borderRadius: 28, padding: '18px 40px', display: 'flex'}}>
          <Img src={staticFile('logo/sabi_wordmark.png')} style={{width: 255, height: 120, display: 'block'}} />
        </div>
      </At>
    </>
  );
};
