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
  faBackward,
  faBan,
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
  faForward,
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
import type { Icon as IconName } from './generated/descriptions';

/** What an icon is drawn from: its width and height, and its outline's paths, as the free set gives them. */
type Drawing = Pick<IconDefinition, 'icon'>;

/** The free set's square every icon is drawn on, and where a drawing's outline stands among its parts. */
const SQUARE = 512;
const OUTLINE_PART = 4;

/** A piano keyboard: a frame round seven white keys parted by lines, with the five black keys of an octave hanging
 * between them, on the set's square. */
const PIANO_KEYBOARD: Drawing = {
  icon: [
    SQUARE,
    SQUARE,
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

/** How far the A reaches across: its right foot's edge. */
const LETTER_A_RIGHT = 872;

/** Back to Arrange: the free set's left arrow, then an A beside it, on one drawing as wide as both. */
const BACK_TO_ARRANGE: Drawing = {
  icon: [LETTER_A_RIGHT, SQUARE, [], '', [String(faArrowLeft.icon[OUTLINE_PART]), LETTER_A]],
};

export const ICONS = {
  refusal: faTriangleExclamation,
  locked: faLock,
  fromAbove: faArrowTurnDown,
  play: faPlay,
  stop: faStop,
  muted: faBan,
  before: faChevronLeft,
  after: faChevronRight,
  moreBefore: faBackward,
  moreAfter: faForward,
} as const;

/** What each icon is drawn from; which command, tab or sidebar mode shows which is declared with it in Rust (answers
 * 1069 to 1071, 1118, 1120, 1123, 1125). */
export const ICON_DRAWINGS: Readonly<Record<IconName, Drawing>> = {
  Arrange: BACK_TO_ARRANGE,
  Bolt: faBolt,
  Burst: faBurst,
  ChartLine: faChartLine,
  Clock: faClock,
  Computer: faComputer,
  Cross: faXmark,
  Curve: faBezierCurve,
  Dice: faDice,
  Divide: faDivide,
  Drum: faDrum,
  Ellipsis: faEllipsis,
  Expand: faUpRightAndDownLeftFromCenter,
  Eye: faEye,
  FileExport: faFileExport,
  FileImport: faFileImport,
  Floppy: faFloppyDisk,
  FolderOpen: faFolderOpen,
  FolderPlus: faFolderPlus,
  Gauge: faGaugeHigh,
  Gear: faGear,
  Grid: faBorderAll,
  Guitar: faGuitar,
  Hand: faHand,
  Key: faKey,
  Keyboard: PIANO_KEYBOARD,
  LargeTable: faTableCellsLarge,
  Layers: faLayerGroup,
  Microphone: faMicrophone,
  Mound: faMound,
  Mountain: faMountain,
  Music: faMusic,
  PaintRoller: faPaintRoller,
  Paragraph: faParagraph,
  PeopleArrows: faPeopleArrows,
  Person: faUser,
  Play: faPlay,
  PlayCircle: faCirclePlay,
  Plus: faPlus,
  Power: faPowerOff,
  Question: faCircleQuestion,
  RotateLeft: faArrowRotateLeft,
  Ruler: faRulerHorizontal,
  Shuffle: faShuffle,
  SimpleGauge: faGaugeSimpleHigh,
  Sliders: faSliders,
  SquareMinus: faSquareMinus,
  SquarePlus: faSquarePlus,
  SquareWave: faWaveSquare,
  Stairs: faStairs,
  Steelpan: faDrumSteelpan,
  Stop: faStop,
  Table: faTableCells,
  TrendUp: faArrowTrendUp,
  Volume: faVolumeHigh,
  Wand: faWandMagicSparkles,
  Water: faWater,
  Wind: faWind,
  Wrench: faScrewdriverWrench,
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
