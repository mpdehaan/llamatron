// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
// Every icon the page draws, from the free solid set, each named for the place that draws it, and the piano keyboard
// llamatron draws itself in the set's solid style and size, since the free set has none (answer 1125); only the icons
// named here are built into the page. An icon is drawn in the color of the text around it, and one icon means one
// thing wherever it stands.
import {
  faArrowDownAZ,
  faArrowRotateLeft,
  faArrowTrendUp,
  faArrowTurnDown,
  faBezierCurve,
  faBolt,
  faBurst,
  faChartLine,
  faChevronLeft,
  faChevronRight,
  faCirclePlay,
  faClock,
  faDiagramProject,
  faDice,
  faDrum,
  faEllipsis,
  faDivide,
  faEye,
  faFileImport,
  faFilter,
  faFolderMinus,
  faFolderOpen,
  faFolderPlus,
  faGaugeHigh,
  faGear,
  faGears,
  faGuitar,
  faHand,
  faKey,
  faLayerGroup,
  faLessThan,
  faLock,
  faMicrophone,
  faMountain,
  faMusic,
  faParagraph,
  faPeopleArrows,
  faPlay,
  faPlus,
  faRulerHorizontal,
  faScrewdriverWrench,
  faShuffle,
  faSliders,
  faSquareMinus,
  faSquarePlus,
  faStairs,
  faStop,
  faTableCells,
  faTriangleExclamation,
  faUpRightAndDownLeftFromCenter,
  faUser,
  faVolumeHigh,
  faWater,
  faWaveSquare,
  faWind,
  faXmark,
  type IconDefinition,
} from '@fortawesome/free-solid-svg-icons';
import type { ActionId } from './generated/descriptions';

/** What an icon is drawn from: its width and height, and its outline's paths, as the free set gives them. */
type Drawing = Pick<IconDefinition, 'icon'>;

/** A piano keyboard: a frame round seven white keys parted by lines, with the five black keys of an octave hanging
 * between them, on the set's square of 512. */
const PIANO_KEYBOARD: Drawing = {
  icon: [
    512,
    512,
    [],
    '',
    'M48 64H464A48 48 0 0 1 512 112V400A48 48 0 0 1 464 448H48A48 48 0 0 1 0 400V112A48 48 0 0 1 48 64Z' +
      'M39 104V408H473V104Z' +
      'M95 104h12V408h-12Z M157 104h12V408h-12Z M219 104h12V408h-12Z' +
      'M281 104h12V408h-12Z M343 104h12V408h-12Z M405 104h12V408h-12Z' +
      'M83 104h36V280h-36Z M145 104h36V280h-36Z M269 104h36V280h-36Z M331 104h36V280h-36Z M393 104h36V280h-36Z',
  ],
};

export const ICONS = {
  refusal: faTriangleExclamation,
  locked: faLock,
  fromAbove: faArrowTurnDown,
  play: faPlay,
  stop: faStop,
  before: faChevronLeft,
  after: faChevronRight,
  back: faLessThan,
} as const;

/** Each tab's icon, by the tab's title: the only identity a tab's description carries. */
export const TAB_ICONS: Readonly<Record<string, Drawing>> = {
  'Track Settings': faScrewdriverWrench,
  'MIDI CCs': faChartLine,
  Chords: faLayerGroup,
  Arp: faArrowTrendUp,
  Accompaniment: faGuitar,
  Musician: faUser,
  Timing: faClock,
  Phrasing: faParagraph,
  Hocket: faPeopleArrows,
  Drift: faWind,
  Shapes: faBezierCurve,
  'More Generators': faEllipsis,
  Settings: faScrewdriverWrench,
  Velocity: faGaugeHigh,
  'Reset Draws': faArrowRotateLeft,
  'Instrument Settings': faScrewdriverWrench,
  Oscillators: faWaveSquare,
  Envelopes: faMountain,
  Filter: faFilter,
  Amp: faVolumeHigh,
  FX: faBolt,
  Modulators: faWater,
  'Mod Matrix': faDiagramProject,
  Voice: faMicrophone,
  // A tab that shows one thing a sidebar's mode lists takes that mode's icon, which means the same thing there.
  Patterns: faTableCells,
  Song: faMusic,
  File: faFolderOpen,
  'Mixer 1': faSliders,
  'Mixer 2': faSliders,
  'Mixer 3': faSliders,
  'Mixer 4': faSliders,
  Master: faSliders,
};

/** The tabs whose icon waits for the user's choice, drawn with their names alone until it is made. */
export const TABS_AWAITING_ICON: readonly string[] = ['Tempo Ramps'];

/** Each of the sidebar's modes' icon, by the mode's title: the only identity a mode's description carries. */
export const MODE_ICONS: Readonly<Record<string, Drawing>> = {
  Set: faFolderOpen,
  Song: faMusic,
  Scales: faStairs,
  Patterns: faTableCells,
  Grooves: faDrum,
  Mixers: faSliders,
  Generators: faGears,
  Draws: faDice,
};

/** The icon of each button that has one (answers 1069 to 1071, 1118, 1120, 1123, 1125); a button with none shows
 * its title. */
export const ACTION_ICONS: Readonly<Partial<Record<ActionId, Drawing>>> = {
  PreviewPattern: faCirclePlay,
  Play: faPlay,
  Listen: faPlay,
  Stop: faStop,
  Silence: faXmark,
  InsertScene: faSquarePlus,
  Fracture: faBurst,
  SceneView: faEye,
  KeyswitchMap: faKey,
  ResetPart: faArrowRotateLeft,
  StepsOrPianoRoll: PIANO_KEYBOARD,
  InsertStep: faSquarePlus,
  RemoveStep: faSquareMinus,
  Size: faUpRightAndDownLeftFromCenter,
  Munge: faShuffle,
  Reconfigure: faGear,
  LoadOver: faFileImport,
  Chord: faLayerGroup,
  Keyswitch: faKey,
  Grab: faHand,
  Split: faDivide,
  EntrySize: faRulerHorizontal,
  New: faPlus,
  Group: faFolderPlus,
  Ungroup: faFolderMinus,
  Sort: faArrowDownAZ,
};

export function Icon({ icon }: { icon: Drawing }) {
  const [width, height, , , paths] = icon.icon;
  return (
    <svg class="icon" viewBox={`0 0 ${width} ${height}`} aria-hidden="true">
      {(Array.isArray(paths) ? paths : [paths]).map((path) => (
        <path d={path} />
      ))}
    </svg>
  );
}
