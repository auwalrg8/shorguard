import React from 'react';
import {AbsoluteFill, Freeze} from 'remotion';
import {C, FONT} from './components/primitives';
import {TIMINGS} from './data/timeline';
import {Explainer} from './Explainer';
import {SCENES} from './scenes';

export const SHEET = {cols: 7, cellW: 270, cellH: 480, gap: 12, label: 34};
const rows = Math.ceil(SCENES.length / SHEET.cols);
export const SHEET_W = SHEET.cols * (SHEET.cellW + SHEET.gap) + SHEET.gap;
export const SHEET_H = rows * (SHEET.cellH + SHEET.label + SHEET.gap) + SHEET.gap;

/** Review aid: every scene frozen at `at` (0..1) of its duration, in one image. */
export const ContactSheet: React.FC<{at: number}> = ({at}) => (
  <AbsoluteFill style={{background: '#202026'}}>
    {SCENES.map((s, k) => {
      const t = TIMINGS[k];
      const frame = t.from + Math.floor(t.duration * at);
      const col = k % SHEET.cols;
      const row = Math.floor(k / SHEET.cols);
      return (
        <div
          key={s.id}
          style={{
            position: 'absolute',
            left: SHEET.gap + col * (SHEET.cellW + SHEET.gap),
            top: SHEET.gap + row * (SHEET.cellH + SHEET.label + SHEET.gap),
            width: SHEET.cellW,
          }}
        >
          <div style={{height: SHEET.label, color: C.white, fontFamily: FONT, fontWeight: 700, fontSize: 22}}>
            {`${s.id}  ·  ${(frame / 60).toFixed(1)}s`}
          </div>
          <div style={{width: SHEET.cellW, height: SHEET.cellH, overflow: 'hidden', position: 'relative'}}>
            <div style={{width: 1080, height: 1920, transform: `scale(${SHEET.cellW / 1080})`, transformOrigin: 'top left'}}>
              <Freeze frame={frame}>
                <Explainer layout="portrait" />
              </Freeze>
            </div>
          </div>
        </div>
      );
    })}
  </AbsoluteFill>
);
