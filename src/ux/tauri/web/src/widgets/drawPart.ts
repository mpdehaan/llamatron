// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
// What one part of an instrument shows drawn on a sheet: its pictures side by side, as many as the room fits, or the Mod
// Matrix's routes, or the output; in two layers, what stays until a setting changes and over it what moves.
import {
  type PartDrawing,
  PartDrawingKinds,
  type PartPicture,
  type PartPictureMoment,
  PartPictureKindKinds,
  type UiOutputReading,
} from '../generated/descriptions';
import { type DrawnOutput, drawOutput, drawOutputLevels } from './drawOutput';
import { type DrawnPicture, drawMovement, drawStill, isPath, type PartLook } from './drawPicture';
import { type DrawnRoutes, drawRouteLevels, drawRoutes } from './drawRoutes';
import { HALF, type Area, type Sheet } from './sheet';

/** The part drawn: what it shows; whether large; whether it shares its tile with others and shows its name there; how
 * loud it is against the loudest, from 0 to 1; the slot of the Mod Matrix that the cursor is on; and the parts a
 * drawing's sides are counted in. */
export type DrawnPart = {
  drawing: PartDrawing;
  look: PartLook;
  level: number;
  slot: number | null;
  side: number;
};

/** What of a part moves now: where the note that sounds is on each of its pictures; how high what each slot of the Mod
 * Matrix reads is, in the parts a drawing's sides are counted in; the output; and the time gone, in milliseconds. */
export type PartMovement = {
  moments: PartPictureMoment[];
  routes: number[];
  output: UiOutputReading | null;
  milliseconds: number;
};

/** The room between two pictures, and the least width of a surface, of a path and of any other, in the sheet's type
 * sizes. */
const GAP = { large: 1.8, small: 1.1, path: 0.2 };
const LEAST_WIDTHS = { surface: 11, large: 9, small: 4.8, path: 1.4 };
/** How much of the width the first of two pictures takes: a filter's curves before its surface, or before a sound
 * through it; and a drum's hit before its harmonics. */
const FIRST_SHARES = { surface: 0.55, curves: 0.6, outline: 0.66 };
/** The least height of a kit's sound against its cell's, for the quietest. */
const LEAST_HEIGHT = 0.3;
/** The name over a large picture that is not the first and says nothing of itself, and the room of its line. */
const NAME = { alpha: 0.85, room: 1.4 };
const isSurface = ({ kind }: PartPicture) => kind.kind === PartPictureKindKinds.Surface;

/** A part's picture by its place among them, in its area. */
type Pane = { at: number; picture: PartPicture; area: Area };

/** The least width that a picture is drawn in. */
function leastWidth(sheet: Sheet, picture: PartPicture, isLarge: boolean): number {
  const least = isLarge ? LEAST_WIDTHS.large : isPath(picture) ? LEAST_WIDTHS.path : LEAST_WIDTHS.small;
  return sheet.textSize * (isSurface(picture) ? LEAST_WIDTHS.surface : least);
}

/** The room between two pictures: little between two small paths, each with room of its own about it. */
function gapOf(sheet: Sheet, pictures: PartPicture[], isLarge: boolean): number {
  const isOfPaths = pictures.every(isPath);
  return sheet.textSize * (isLarge ? GAP.large : isOfPaths ? GAP.path : GAP.small);
}

/** The pictures that a sheet has the width for: without a tile's surface where it does not fit, then without the
 * first ones on a tile, which say least alone, or the last ones where they are large; one at least. */
function fitting(sheet: Sheet, pictures: { at: number; picture: PartPicture }[], isLarge: boolean) {
  const taken = (shown: typeof pictures) => {
    const placed = shown.map(({ picture }) => picture);
    const gap = gapOf(sheet, placed, isLarge);
    return placed.reduce((width, picture) => width + leastWidth(sheet, picture, isLarge) + gap, -gap);
  };
  let shown = pictures;
  while (shown.length > 1 && taken(shown) > sheet.width) {
    const withoutSurface = shown.filter(({ picture }) => !isSurface(picture));
    const isShorter = withoutSurface.length > 0 && withoutSurface.length < shown.length;
    shown = isShorter ? withoutSurface : isLarge ? shown.slice(0, -1) : shown.slice(1);
  }
  return shown;
}

/** The share of the width that each of some pictures takes. */
function sharesOf(pictures: PartPicture[]): number[] {
  const [first, second] = pictures;
  if (!first || !second || pictures.length > 1 + 1 || isPath(first)) {
    return pictures.map(() => 1 / pictures.length);
  }
  const isOutline = first.kind.kind === PartPictureKindKinds.Outline;
  const isSwept = first.points.length > 0;
  const curves = isSurface(second) ? FIRST_SHARES.surface : isSwept ? FIRST_SHARES.curves : HALF;
  const share = isOutline ? FIRST_SHARES.outline : curves;
  return [share, 1 - share];
}

/** Where each of the pictures that a sheet shows is on it: in a tile that others share, those of the first one's kind. */
function panesOf(sheet: Sheet, pictures: PartPicture[], { isLarge, isPlain }: PartLook): Pane[] {
  const numbered = pictures.map((picture, at) => ({ at, picture }));
  const placed = numbered.filter(({ picture }) => (isLarge ? picture.is_in_panel : picture.is_on_tile));
  const kind = placed[0]?.picture.kind.kind;
  const shown = isPlain ? placed.filter(({ picture }) => picture.kind.kind === kind) : placed;
  const fitted = fitting(sheet, shown, isLarge);
  const drawn = fitted.map(({ picture }) => picture);
  const [shares, gap] = [sharesOf(drawn), gapOf(sheet, drawn, isLarge)];
  const room = sheet.width - gap * (fitted.length - 1);
  let x = 0;
  return fitted.map((pane, place) => {
    const width = room * (shares[place] ?? 1);
    const area = { x, y: 0, width, height: sheet.height };
    x += width + gap;
    return { ...pane, area };
  });
}

/** The area of a kit's sound in its cell: as wide as its share of the time that the kit's are drawn over, and as high as
 * its level. */
function soundArea(area: Area, picture: PartPicture, { look, level, side }: DrawnPart): Area {
  if (!look.isPlain || picture.kind.kind !== PartPictureKindKinds.Outline) {
    return area;
  }
  const height = area.height * Math.min(1, LEAST_HEIGHT + level);
  return { ...area, y: (area.height - height) * HALF, width: area.width * (picture.time_share / side), height };
}

/** Whether a picture has its name over it: a large one after the first, but one with a caption, which says it. */
const isNamed = ({ look }: DrawnPart, picture: PartPicture, place: number) =>
  look.isLarge && place > 0 && picture.caption === null;

/** The area under a picture's name. */
function underName(sheet: Sheet, area: Area): Area {
  const room = sheet.textSize * NAME.room;
  return { ...area, y: area.y + room, height: area.height - room };
}

/** Draws each picture of a part on its own area. */
function onPanes(sheet: Sheet, part: DrawnPart, draw: (pane: Pane, area: Sheet, drawn: DrawnPicture) => void): void {
  if (part.drawing.kind !== PartDrawingKinds.Pictures) {
    return;
  }
  for (const [place, pane] of panesOf(sheet, part.drawing.drawn, part.look).entries()) {
    const { picture } = pane;
    const room = isNamed(part, picture, place) ? underName(sheet, pane.area) : pane.area;
    const isAmber = part.look.isLarge ? !isSurface(picture) : part.look.isOnDark && picture.points.length > 0;
    const drawn = { picture, look: { ...part.look, isAmber }, side: part.side };
    sheet.within(soundArea(room, picture, part), (area) => {
      draw(pane, area, drawn);
    });
  }
}

const routesOf = (part: DrawnPart): DrawnRoutes | null =>
  part.drawing.kind === PartDrawingKinds.Flows
    ? { flows: part.drawing.drawn, isLarge: part.look.isLarge, slot: part.slot, side: part.side }
    : null;

const outputOf = (part: DrawnPart): DrawnOutput | null =>
  part.drawing.kind === PartDrawingKinds.Output
    ? { output: part.drawing.drawn, isLarge: part.look.isLarge, side: part.side }
    : null;

/** Whether a part shows anything on a sheet: a part that is off, a Mod Matrix with no route and a figure do not. */
export function hasDrawing(drawing: PartDrawing | undefined): boolean {
  switch (drawing?.kind) {
    case PartDrawingKinds.Pictures:
      return drawing.drawn.length > 0;
    case PartDrawingKinds.Flows:
      return drawing.drawn.flows.length > 0;
    case PartDrawingKinds.Output:
      return true;
    case PartDrawingKinds.Figure:
    case undefined:
      return false;
  }
}

/** Whether a part has a point that moves without any sound. */
export const hasPath = ({ drawing }: DrawnPart) =>
  drawing.kind === PartDrawingKinds.Pictures && drawing.drawn.some(isPath);

/** The pictures, by their places, whose own curve the note that sounds now replaces. */
export const movedCurves = (moments: PartPictureMoment[]) =>
  moments.flatMap(({ picture, curve }) => (curve.length > 0 ? [picture] : []));

/** What of a part stays as it is until a setting changes. */
export function drawPartStill(sheet: Sheet, part: DrawnPart, moved: number[]): void {
  const [routes, output] = [routesOf(part), outputOf(part)];
  if (routes) {
    drawRoutes(sheet, routes);
  } else if (output) {
    drawOutput(sheet, output);
  }
  if (part.drawing.kind === PartDrawingKinds.Pictures) {
    panesOf(sheet, part.drawing.drawn, part.look).forEach(({ picture, area }, place) => {
      if (isNamed(part, picture, place)) {
        sheet.text(picture.heading, [area.x, sheet.textSize * HALF], { alpha: NAME.alpha });
      }
    });
  }
  onPanes(sheet, part, ({ at }, area, drawn) => {
    drawStill(area, drawn, moved.includes(at));
  });
}

/** What of a part moves, over what stays. */
export function drawPartMovement(sheet: Sheet, part: DrawnPart, now: PartMovement): void {
  const [routes, output] = [routesOf(part), outputOf(part)];
  if (routes) {
    drawRouteLevels(sheet, routes, now.routes);
  } else if (output && now.output) {
    drawOutputLevels(sheet, output, now.output);
  }
  onPanes(sheet, part, ({ at }, area, drawn) => {
    const moment = now.moments.find(({ picture }) => picture === at);
    drawMovement(area, drawn, { moment, milliseconds: now.milliseconds });
  });
}
