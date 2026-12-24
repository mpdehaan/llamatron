// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
// A part that no curve can show, drawn by what it stands for, such as the robot that speaks, a thin line, and beside it
// blocks in three shades made from the part's settings, the same for the same settings.
import { type FigureShade, FigureShadeValues, type PartFigure as Figure } from '../generated/descriptions';
import { ArtworkDrawing } from './Artwork';

/** The class of each shade; a clear block is the ground under it. */
const SHADE_CLASSES: Readonly<Record<FigureShade, string | null>> = {
  [FigureShadeValues.Clear]: null,
  [FigureShadeValues.Light]: 'light',
  [FigureShadeValues.Middle]: 'middle',
  [FigureShadeValues.Dark]: 'dark',
};

function Blocks({ blocks }: { blocks: FigureShade[][] }) {
  const across = blocks[0]?.length ?? 0;
  return (
    <svg class="figure-blocks" viewBox={`0 0 ${across} ${blocks.length}`} aria-hidden="true">
      {blocks.flatMap((row, down) =>
        row.map((shade, at) => {
          const shown = SHADE_CLASSES[shade];
          return shown && <rect class={shown} x={at} y={down} width={1} height={1} />;
        }),
      )}
    </svg>
  );
}

export function PartFigure({ figure }: { figure: Figure }) {
  return (
    <div class="part-figure">
      <ArtworkDrawing picture={figure.portrait} />
      <Blocks blocks={figure.blocks} />
    </div>
  );
}
