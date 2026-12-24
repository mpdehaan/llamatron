// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
// What a part of an instrument shows, on its tile and large beside its settings: a canvas that its pictures, its routes
// or its output are drawn on, or a figure for a part that no curve can show.
import { memo } from 'preact/compat';
import { useLayoutEffect, useRef } from 'preact/hooks';
import { type PartDrawing, PartDrawingKinds } from '../generated/descriptions';
import { fitAndWatch } from './fitting';
import { type CanvasPart, PartCanvas } from './partCanvases';
import { PartFigure } from './PartFigure';
import { tokenOf } from './tokens';

/** The class of the canvases. */
export const PART_CANVAS = 'part-canvas';

/** The style sheet's token of the parts a drawing's width and its height are counted in, written from the Rust. */
const SIDE_TOKEN = '--part-picture-side';
/** The loudest a part is, in percent. */
const FULL_LEVEL = 100;

/** A part to draw: its key and what it shows; whether large, beside its settings; whether it shares its tile with others
 * and is drawn without marks; whether its tile is the chosen one, and whether nothing uses it; how loud it is, in percent
 * of the loudest; and the slot of the Mod Matrix that the cursor is on. */
export type PartShown = {
  partKey: string;
  drawing: PartDrawing;
  isLarge?: boolean;
  isPlain?: boolean;
  isChosen?: boolean;
  isUnused?: boolean;
  level?: number;
  slot?: number | null;
};

function canvasPart(shown: PartShown): CanvasPart {
  const { drawing, isLarge = false, isPlain = false, isChosen = false, level = FULL_LEVEL, slot = null } = shown;
  const look = { isLarge, isPlain, isOnDark: isLarge || isChosen };
  const part = { drawing, look, level: level / FULL_LEVEL, slot, side: tokenOf(SIDE_TOKEN) };
  return { key: shown.partKey, part, isUnused: shown.isUnused ?? false };
}

function CanvasDrawing(shown: PartShown) {
  const canvas = useRef<HTMLCanvasElement>(null);
  useLayoutEffect(() => {
    const element = canvas.current;
    if (!element) {
      return;
    }
    const drawn = new PartCanvas(element, canvasPart(shown));
    const forget = drawn.show();
    const unwatch = fitAndWatch(element, () => {
      drawn.draw();
    });
    return () => {
      unwatch();
      forget();
    };
  });
  return (
    <div class="part-canvas-room">
      <canvas class={shown.isLarge ? `${PART_CANVAS} large` : PART_CANVAS} ref={canvas} aria-hidden="true" />
    </div>
  );
}

function Shown(shown: PartShown) {
  const { drawing } = shown;
  return drawing.kind === PartDrawingKinds.Figure ? (
    <PartFigure figure={drawing.drawn} />
  ) : (
    <CanvasDrawing {...shown} />
  );
}

/** A part drawn again only where anything of it is another. */
export const PartDrawn = memo(Shown);
