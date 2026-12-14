// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
// Every icon the page draws, from the free solid set, each named for the place that draws it, and the piano keyboard
// llamatron draws itself in the set's solid style and size, since the free set has none (answer 1125); only the icons
// named here are built into the page. An icon is drawn in the color of the text around it, and one icon means one
// thing wherever it stands.
import {
  faArrowLeft,
  faPaintRoller,
  faArrowRotateLeft,
  faArrowTrendUp,
  faArrowTurnDown,
  faBezierCurve,
  faBolt,
  faBorderAll,
  faBurst,
  faChartLine,
  faChevronLeft,
  faChevronRight,
  faCirclePlay,
  faCircleQuestion,
  faClock,
  faComputer,
  faDice,
  faDrum,
  faDrumSteelpan,
  faEllipsis,
  faDivide,
  faEye,
  faFileExport,
  faFileImport,
  faFloppyDisk,
  faFolderOpen,
  faFolderPlus,
  faGaugeHigh,
  faGaugeSimpleHigh,
  faGear,
  faGuitar,
  faHand,
  faKey,
  faLayerGroup,
  faLock,
  faMicrophone,
  faMound,
  faMountain,
  faMusic,
  faParagraph,
  faPeopleArrows,
  faPlay,
  faPlus,
  faPowerOff,
  faRulerHorizontal,
  faScrewdriverWrench,
  faShuffle,
  faSliders,
  faSquareMinus,
  faSquarePlus,
  faStairs,
  faStop,
  faTableCells,
  faTableCellsLarge,
  faTriangleExclamation,
  faUpRightAndDownLeftFromCenter,
  faUser,
  faVolumeHigh,
  faWandMagicSparkles,
  faWater,
  faWaveSquare,
  faWind,
  faXmark,
  type IconDefinition,
} from '@fortawesome/free-solid-svg-icons';
import type { UiActionId, UiModeId, UiTabId } from './generated/descriptions';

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

/** A capital A, as tall as the free set's icons, drawn in their solid style, its counter cut out. */
const LETTER_A = 'M488 480L640 32H720L872 480H796L762 380H598L564 480Z M618 316H742L680 128Z';

/** Back to Arrange: the free set's left arrow, then an A beside it, on one drawing as wide as both. */
const BACK_TO_ARRANGE: Drawing = { icon: [872, 512, [], '', [String(faArrowLeft.icon[4]), LETTER_A]] };

export const ICONS = {
  refusal: faTriangleExclamation,
  locked: faLock,
  fromAbove: faArrowTurnDown,
  play: faPlay,
  stop: faStop,
  before: faChevronLeft,
  after: faChevronRight,
} as const;

/** Each tab's icon, by the tab's name; a side has none. */
export const TAB_ICONS: Readonly<Partial<Record<UiTabId, Drawing>>> = {
  TrackSettings: faScrewdriverWrench,
  MidiCcs: faChartLine,
  Chords: faLayerGroup,
  Arp: faArrowTrendUp,
  Accompaniment: faGuitar,
  Musician: faUser,
  Timing: faClock,
  Phrasing: faParagraph,
  Hocket: faPeopleArrows,
  Drift: faWind,
  Shapes: faBezierCurve,
  MoreGenerators: faEllipsis,
  Settings: faScrewdriverWrench,
  Velocity: faGaugeHigh,
  ResetDraws: faArrowRotateLeft,
  InstrumentSettings: faScrewdriverWrench,
  Oscillators: faWaveSquare,
  Envelopes: faMountain,
  Filter: faMound,
  Amp: faVolumeHigh,
  Fx: faBolt,
  Modulators: faWater,
  ModMatrix: faTableCellsLarge,
  Voice: faMicrophone,
  // A tab that shows one thing a sidebar's mode lists takes that mode's icon, which means the same thing there.
  Patterns: faTableCells,
  Song: faMusic,
  Set: faFolderOpen,
  Mixer: faSliders,
  TempoRamps: faGaugeSimpleHigh,
  // A pattern's tabs: its settings, as every Settings tab; its piano roll, as the Tab key's action; its steps; a kit's
  // grid.
  Details: faScrewdriverWrench,
  Roll: PIANO_KEYBOARD,
  Grid: faBorderAll,
  Kit: faDrumSteelpan,
};

/** Each of the sidebar's modes' icon, by the mode's name. */
export const MODE_ICONS: Readonly<Record<UiModeId, Drawing>> = {
  Scales: faStairs,
  Patterns: faTableCells,
  Grooves: faDrum,
  Mixers: faSliders,
  Generators: faComputer,
  Draws: faDice,
};

/** The icon of each button that has one (answers 1069 to 1071, 1118, 1120, 1123, 1125); a button with none shows
 * its title. */
export const ACTION_ICONS: Readonly<Partial<Record<UiActionId, Drawing>>> = {
  PreviewPattern: faCirclePlay,
  Play: faPlay,
  Listen: faPlay,
  Stop: faStop,
  Silence: faXmark,
  Back: faXmark,
  BackToArrange: BACK_TO_ARRANGE,
  InsertScene: faSquarePlus,
  Fracture: faBurst,
  SceneView: faEye,
  // A gear opens a page of settings: the set's File/Global page from the top bar, the song's from Arrange's corner.
  SetSettings: faGear,
  SongSettings: faGear,
  Open: faFolderOpen,
  Save: faFloppyDisk,
  Export: faFileExport,
  KeysList: faCircleQuestion,
  Power: faPowerOff,
  KeyswitchMap: faKey,
  ResetPart: faArrowRotateLeft,
  InsertStep: faSquarePlus,
  RemoveStep: faSquareMinus,
  Size: faUpRightAndDownLeftFromCenter,
  Munge: faShuffle,
  LoadOver: faFileImport,
  Chord: faLayerGroup,
  Keyswitch: faKey,
  Grab: faHand,
  Split: faDivide,
  EntrySize: faRulerHorizontal,
  Add: faPlus,
  Group: faFolderPlus,
  SongWizard: faWandMagicSparkles,
  GlassColor: faPaintRoller,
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
