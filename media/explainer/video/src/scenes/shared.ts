// Positions shared by consecutive scenes, so a scene that continues another lines up exactly.
import type {Level} from '../components/ResultCard';

/** Scenes 5–7: the two locks whose public key is visible from day one. */
export const DAY_ONE = [
  {x: 300, label: 'P2PK'},
  {x: 780, label: 'TAPROOT (P2TR)'},
];
export const DAY_ONE_Y = 470;
export const DAY_ONE_S = 1.2;
/** Where scene 7 moves them to. */
export const DAY_ONE_UP_Y = 300;
export const DAY_ONE_UP_S = 0.9;

/** Scenes 7–9: the hash-hidden lock. */
export const HIDDEN = {x: 540, y: 760, s: 1.15, label: 'P2PKH / P2WPKH'};
export const HIDDEN_BIG = {x: 540, y: 520, s: 1.6};
export const labelY = (y: number, s: number) => y + 110 * s + 62;

/** Scenes 14–15: the terminal. */
export const TERM = {x: 50, y: 300, w: 980, h: 760, fontSize: 20};

/** Scenes 10–11: the supply bar. */
export const BAR = {x: 110, y: 600, w: 860, h: 90};

/** Scenes 20–21: result cards, in the order Shorguard lists the levels. */
export const LEVEL_ORDER: Level[] = ['EXPOSED_AT_REST', 'EXPOSED_ON_SPEND', 'NOT_EXPOSED', 'UNDETERMINED'];
export const CARD_SLOTS = [320, 450, 580, 710];
