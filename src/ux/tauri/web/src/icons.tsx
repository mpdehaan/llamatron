// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
// Every icon the page draws, from the free solid set, each named for the place that draws it, and the piano keyboard,
// the MIDI port and the slashed headphones llamatron draws itself in the set's solid style and size, since the free set
// has none (answer 1125, MIDI-1.2), and the llama, its own dots; only the icons named here are built into the page. An icon is drawn in the color
// of the text around it, and one icon means one thing wherever it stands.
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
  faGlobe,
  faGuitar,
  faHand,
  faHeadphones,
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

/** A round five-pin MIDI socket, in the set's solid style on its square: a ring, the key's notch inside it at the
 * foot, and five pins on an arc over the middle, so that it shows the port a MIDI keyboard plugs into (MIDI-1.2). */
const MIDI_PORT: Drawing = {
  icon: [
    SQUARE,
    SQUARE,
    [],
    '',
    'M256 0A256 256 0 1 1 256 512A256 256 0 1 1 256 0Z M256 48A208 208 0 1 0 256 464A208 208 0 1 0 256 48Z' +
      'M216 424H296V472H216Z' +
      'M96 256A32 32 0 1 1 160 256A32 32 0 1 1 96 256Z M134 166A32 32 0 1 1 198 166A32 32 0 1 1 134 166Z' +
      'M224 128A32 32 0 1 1 288 128A32 32 0 1 1 224 128Z M314 166A32 32 0 1 1 378 166A32 32 0 1 1 314 166Z' +
      'M352 256A32 32 0 1 1 416 256A32 32 0 1 1 352 256Z',
  ],
};

/** The headphones' width in the free set's drawing. */
const HEADPHONES_WIDTH = 448;

/** The headphones crossed by a slash from their upper left to their lower right, drawn the other way round from the
 * headphones' outline so that it is cut out of them where it crosses them and drawn in ink across the gap between, the
 * headphones shown while Audition notes is off (MIDI-1.2). */
const HEADPHONES_SLASHED: Drawing = {
  icon: [HEADPHONES_WIDTH, SQUARE, [], '', `${String(faHeadphones.icon[OUTLINE_PART])}M33 2L448 482L415 510L0 30Z`],
};

/** The llama's dots across and down: the finer of the outlines first drawn (3914 B). */
const LLAMA_DOTS = 24;

/** The llama, llamatron's own, facing right: the outline of its shape on a grid of dots, each row's runs of dots one
 * rectangle, standing in the path in place of Arrange's name (UX-96). */
const LLAMA: Drawing = {
  icon: [
    LLAMA_DOTS,
    LLAMA_DOTS,
    [],
    '',
    'M15 0h1v1h-1ZM18 0h1v1h-1ZM15 1h1v1h-1ZM18 1h1v1h-1ZM14 2h1v1h-1ZM16 2h4v1h-4ZM14 3h1v1h-1ZM17 3h1v1h-1Z' +
      'M19 3h4v1h-4ZM14 4h1v1h-1ZM18 4h1v1h-1ZM22 4h1v1h-1ZM14 5h1v1h-1ZM18 5h5v1h-5ZM14 6h1v1h-1ZM17 6h1v1h-1Z' +
      'M14 7h1v1h-1ZM17 7h1v1h-1ZM14 8h1v1h-1ZM17 8h1v1h-1ZM14 9h1v1h-1ZM17 9h1v1h-1ZM14 10h1v1h-1ZM17 10h1v1h-1Z' +
      'M1 11h13v1h-13ZM17 11h1v1h-1ZM1 12h2v1h-2ZM17 12h1v1h-1ZM3 13h1v1h-1ZM17 13h1v1h-1ZM3 14h1v1h-1Z' +
      'M17 14h1v1h-1ZM3 15h1v1h-1ZM17 15h1v1h-1ZM3 16h1v1h-1ZM6 16h1v1h-1ZM9 16h4v1h-4ZM15 16h1v1h-1Z' +
      'M17 16h1v1h-1ZM4 17h2v1h-2ZM7 17h2v1h-2ZM13 17h2v1h-2ZM16 17h2v1h-2ZM4 18h2v1h-2ZM7 18h2v1h-2Z' +
      'M13 18h2v1h-2ZM16 18h2v1h-2ZM4 19h2v1h-2ZM7 19h2v1h-2ZM13 19h2v1h-2ZM16 19h2v1h-2ZM4 20h2v1h-2Z' +
      'M7 20h2v1h-2ZM13 20h2v1h-2ZM16 20h2v1h-2ZM4 21h2v1h-2ZM7 21h2v1h-2ZM13 21h2v1h-2ZM16 21h2v1h-2Z' +
      'M4 22h2v1h-2ZM7 22h2v1h-2ZM13 22h2v1h-2ZM16 22h2v1h-2Z',
  ],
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
  ArrowLeft: faArrowLeft,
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
  Globe: faGlobe,
  Grid: faBorderAll,
  Guitar: faGuitar,
  Hand: faHand,
  Headphones: faHeadphones,
  HeadphonesSlashed: HEADPHONES_SLASHED,
  Key: faKey,
  Keyboard: PIANO_KEYBOARD,
  LargeTable: faTableCellsLarge,
  Layers: faLayerGroup,
  Llama: LLAMA,
  Microphone: faMicrophone,
  MidiPort: MIDI_PORT,
  Mound: faMound,
  Mountain: faMountain,
  Music: faMusic,
  PaintRoller: faPaintRoller,
  Paragraph: faParagraph,
  PeopleArrows: faPeopleArrows,
  Person: faUser,
  Play: faPlay,
  PlayCircle: faCirclePlay,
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
