import type React from 'react';

/**
 * Frame (relative to the scene's start) at which a phrase of this scene's voiceover is
 * spoken. `n` picks a later occurrence; `end` gives the frame the phrase ends.
 * Throws if the phrase isn't in the scene's lines, so a script change can't silently
 * break the sync.
 */
export type Cue = (phrase: string, opts?: {n?: number; end?: boolean}) => number;

export type SceneProps = {cue: Cue; dur: number};

export type SceneSpec = {
  id: number;
  /** Voiceover section (1-based) and line (0-based) where this scene starts. */
  section: number;
  line: number;
  /** Caption words to show in orange (from the storyboard). */
  highlights: string[];
  bg?: 'dark' | 'orange';
  /** Continues the previous scene's picture: no fade between them. */
  cont?: boolean;
  /** Fade-in length in frames (default 14). */
  fadeIn?: number;
  Component: React.FC<SceneProps>;
};
