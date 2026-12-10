// The 26 storyboard scenes (../../storyboard.md). Each starts at a line of the voiceover
// (script.md: section number from 1, line number from 0) and runs until the next scene.
import {Scene01} from './Scene01';
import {Scene02} from './Scene02';
import {Scene03} from './Scene03';
import {Scene04} from './Scene04';
import {Scene05} from './Scene05';
import {Scene06} from './Scene06';
import {Scene07} from './Scene07';
import {Scene08} from './Scene08';
import {Scene09} from './Scene09';
import {Scene10} from './Scene10';
import {Scene11} from './Scene11';
import {Scene12} from './Scene12';
import {Scene13} from './Scene13';
import {Scene14} from './Scene14';
import {Scene15} from './Scene15';
import {Scene16} from './Scene16';
import {Scene17} from './Scene17';
import {Scene18} from './Scene18';
import {Scene19} from './Scene19';
import {Scene20} from './Scene20';
import {Scene21} from './Scene21';
import {Scene22} from './Scene22';
import {Scene23} from './Scene23';
import {Scene24} from './Scene24';
import {Scene25} from './Scene25';
import {Scene26} from './Scene26';
import type {SceneSpec} from './types';

export const SCENES: SceneSpec[] = [
  // Hook
  {id: 1, section: 1, line: 0, highlights: ['new design', 'old addresses'], Component: Scene01},
  {id: 2, section: 1, line: 1, highlights: ['public key', 'visible'], Component: Scene02},
  // Why an exposed public key matters
  {id: 3, section: 2, line: 0, highlights: ['quantum computer', "Shor's algorithm"], Component: Scene03},
  {id: 4, section: 2, line: 1, highlights: ['needs to see', 'public key'], Component: Scene04},
  // Which coins are exposed, and how keys get exposed
  {id: 5, section: 3, line: 0, highlights: ['from day one'], Component: Scene05},
  {id: 6, section: 3, line: 1, highlights: ['pay-to-public-key', 'Taproot'], cont: true, Component: Scene06},
  {id: 7, section: 3, line: 2, highlights: ['hide', 'hash'], cont: true, Component: Scene07},
  {id: 8, section: 3, line: 3, highlights: ['Spending', 'reveals'], cont: true, Component: Scene08},
  {id: 9, section: 3, line: 4, highlights: ['same address', 'exposed'], cont: true, Component: Scene09},
  {id: 10, section: 3, line: 5, highlights: ['35.4 percent'], bg: 'orange', Component: Scene10},
  {id: 11, section: 3, line: 6, highlights: ['address reuse'], bg: 'orange', cont: true, Component: Scene11},
  // What Shorguard is
  {id: 12, section: 4, line: 0, highlights: ['which coins'], Component: Scene12},
  {id: 13, section: 4, line: 1, highlights: ['Shorguard', 'open source', 'offline'], bg: 'orange', Component: Scene13},
  {id: 14, section: 4, line: 3, highlights: ['address', 'extended public key', 'transaction'], Component: Scene14},
  {id: 15, section: 4, line: 4, highlights: ['exposed', 'why'], cont: true, Component: Scene15},
  // How it works, in four steps
  {id: 16, section: 5, line: 0, highlights: ['how it works'], bg: 'orange', fadeIn: 4, Component: Scene16},
  {id: 17, section: 5, line: 1, highlights: ['One', 'kind of output'], Component: Scene17},
  {id: 18, section: 5, line: 2, highlights: ['Two', 'public key'], Component: Scene18},
  {id: 19, section: 5, line: 3, highlights: ['Three', 'published earlier'], Component: Scene19},
  {id: 20, section: 5, line: 4, highlights: ['Four', 'four levels'], Component: Scene20},
  {id: 21, section: 5, line: 5, highlights: ['undetermined', 'never guesses'], cont: true, Component: Scene21},
  // What to do
  {id: 22, section: 6, line: 0, highlights: ['fresh address', 'never spent'], Component: Scene22},
  {id: 23, section: 6, line: 1, highlights: ['hides the key'], Component: Scene23},
  // Storyboard asked for "not / quantum-safe / not live yet"; the VO says "doesn't" and "is live yet".
  {id: 24, section: 6, line: 2, highlights: ["doesn't", 'quantum-safe', 'live yet'], Component: Scene24},
  // What it is not
  {id: 25, section: 7, line: 0, highlights: ["doesn't move", 'hold', 'private key'], Component: Scene25},
  // Close
  {id: 26, section: 8, line: 0, highlights: ['github.com/auwalrg8/shorguard.', 'Sabi Wallet'], bg: 'orange', fadeIn: 30, Component: Scene26},
];
