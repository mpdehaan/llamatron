// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
// Every icon the page draws, from the free solid set, each named for the place that draws it; only the icons named
// here are built into the page. An icon is drawn in the color of the text around it, and one icon means one thing
// wherever it stands.
import {
  faArrowRotateLeft,
  faArrowTrendUp,
  faArrowTurnDown,
  faBezierCurve,
  faBolt,
  faChartLine,
  faClock,
  faDiagramProject,
  faDice,
  faDrum,
  faEllipsis,
  faFilter,
  faFolderOpen,
  faGaugeHigh,
  faGears,
  faGuitar,
  faLayerGroup,
  faLock,
  faMicrophone,
  faMountain,
  faMusic,
  faParagraph,
  faPeopleArrows,
  faPlay,
  faScrewdriverWrench,
  faSliders,
  faStairs,
  faStop,
  faTableCells,
  faTriangleExclamation,
  faUser,
  faVolumeHigh,
  faWater,
  faWaveSquare,
  faWind,
  type IconDefinition,
} from '@fortawesome/free-solid-svg-icons';

export const ICONS = {
  refusal: faTriangleExclamation,
  locked: faLock,
  fromAbove: faArrowTurnDown,
  play: faPlay,
  stop: faStop,
} as const;

/** Each tab's icon, by the tab's title: the only identity a tab's description carries. */
export const TAB_ICONS: Readonly<Record<string, IconDefinition>> = {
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
};

/** Each of the sidebar's modes' icon, by the mode's title: the only identity a mode's description carries. */
export const MODE_ICONS: Readonly<Record<string, IconDefinition>> = {
  Set: faFolderOpen,
  Song: faMusic,
  Scales: faStairs,
  Patterns: faTableCells,
  Grooves: faDrum,
  Mixers: faSliders,
  Generators: faGears,
  Draws: faDice,
};

export function Icon({ icon }: { icon: IconDefinition }) {
  const [width, height, , , paths] = icon.icon;
  return (
    <svg class="icon" viewBox={`0 0 ${width} ${height}`} aria-hidden="true">
      {(Array.isArray(paths) ? paths : [paths]).map((path) => (
        <path d={path} />
      ))}
    </svg>
  );
}
