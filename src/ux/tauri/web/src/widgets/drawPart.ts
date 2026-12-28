// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
// What one part of an instrument shows drawn on a sheet, on its tile or in the panel: its pictures for that place side by
// side, as many as the room fits, or the Mod Matrix's routes, or the output; in two layers, what stays until a setting
// changes and over it what moves.
import {
  type PartDrawing,
  PartDrawingKinds,
  type PartPicture,
  type PartPictureMoment,
  PartPictureKindValues,
  type PartPictures,
  type UiOutputReading,
} from '../generated/descriptions';
import { type DrawnOutput, drawOutput, drawOutputLevels } from './drawOutput';
import { type DrawnPicture, drawMoment, drawStill, isPath, type PartLook } from './drawPicture';
import { type DrawnRoutes, drawRouteLevels, drawRoutes } from './drawRoutes';
import { HALF, type Area, type Sheet } from './sheet';

/** The part drawn: what it shows; how it is drawn; how loud it is against the loudest, from 0 to 1; the slot of the Mod
 * Matrix that the cursor is on; and the parts a drawing's sides are counted in. */
export type DrawnPart = {
  drawing: PartDrawing;
  look: PartLook;
  level: number;
  slot: number | null;
  side: number;
};

/** What of a part moves now: where the note that sounds is on each of its pictures; how high what each slot of the Mod
 * Matrix reads is, in the parts a drawing's sides are counted in; and the output. */
export type PartMovement = {
  moments: PartPictureMoment[];
  routes: number[];
  output: UiOutputReading | null;
};

/** The room between two paths and between any other pictures, and the least width of a surface, of a path and of any
 * other, in the sheet's type sizes. */
const GAP = { paths: 0.2, others: 1.1 };
const LEAST_WIDTHS = { surface: 11, path: 1.4, other: 4.8 };
/** How much of the width the first of two pictures takes: a filter's curves before its surface, and a drum's hit before
 * its harmonics. */
const FIRST_SHARES = { surface: 0.55, outline: 0.66 };
/** The least height of a kit's sound against its cell's, for the quietest. */
const LEAST_HEIGHT = 0.3;
/** The name over a large picture that says nothing of itself, and the room of its line. */
const NAME = { alpha: 0.85, room: 1.4 };
const isSurface = ({ kind }: PartPicture) => kind === PartPictureKindValues.Surface;

/** A part's picture by its place among them, in its area. */
type Pane = { at: number; picture: PartPicture; area: Area };

/** The least width that a picture is drawn in. */
function leastWidth(sheet: Sheet, picture: PartPicture): number {
  const least = isPath(picture) ? LEAST_WIDTHS.path : LEAST_WIDTHS.other;
  return sheet.textSize * (isSurface(picture) ? LEAST_WIDTHS.surface : least);
}

/** The room between two pictures: little between two paths, each with room of its own about it. */
const gapOf = (sheet: Sheet, pictures: PartPicture[]) =>
  sheet.textSize * (pictures.every(isPath) ? GAP.paths : GAP.others);

/** The pictures that a sheet has the width for: without a surface where it does not fit, then without the first ones,
 * which say least alone; one at least on a tile, and none in a panel where not one fits beside the settings. */
function fitting(sheet: Sheet, pictures: { at: number; picture: PartPicture }[], { isLarge }: PartLook) {
  const fewest = isLarge ? 0 : 1;
  const taken = (shown: typeof pictures) => {
    const placed = shown.map(({ picture }) => picture);
    const gap = gapOf(sheet, placed);
    return placed.reduce((width, picture) => width + leastWidth(sheet, picture) + gap, -gap);
  };
  let shown = pictures;
  while (shown.length > fewest && taken(shown) > sheet.width) {
    const withoutSurface = shown.filter(({ picture }) => !isSurface(picture));
    const isShorter = withoutSurface.length > 0 && withoutSurface.length < shown.length;
    shown = isShorter ? withoutSurface : shown.slice(1);
  }
  return shown;
}

/** The share of the width that each of some pictures takes. */
function sharesOf(pictures: PartPicture[]): number[] {
  const [first, second] = pictures;
  if (!first || !second || pictures.length > 1 + 1 || isPath(first)) {
    return pictures.map(() => 1 / pictures.length);
  }
  const isOutline = first.kind === PartPictureKindValues.Outline;
  const share = isOutline ? FIRST_SHARES.outline : isSurface(second) ? FIRST_SHARES.surface : HALF;
  return [share, 1 - share];
}

/** Where each of the pictures that a sheet shows is on it: those of the panel where the part is drawn large, and those of
 * its tile where it is not. */
function panesOf(sheet: Sheet, { made }: PartPictures, look: PartLook): Pane[] {
  const numbered = made.map((picture, at) => ({ at, picture }));
  const placed = numbered.filter(({ picture }) => picture.is_in_panel === look.isLarge);
  const fitted = fitting(sheet, placed, look);
  const drawn = fitted.map(({ picture }) => picture);
  const [shares, gap] = [sharesOf(drawn), gapOf(sheet, drawn)];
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
  if (!look.isPlain || picture.kind !== PartPictureKindValues.Outline) {
    return area;
  }
  const height = area.height * Math.min(1, LEAST_HEIGHT + level);
  return { ...area, y: (area.height - height) * HALF, width: area.width * (picture.time_share / side), height };
}

/** Whether a picture has its name over it: a large one, but one with a caption, which says it. */
const isNamed = ({ look }: DrawnPart, picture: PartPicture) => look.isLarge && picture.caption === null;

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
  for (const pane of panesOf(sheet, part.drawing.drawn, part.look)) {
    const { picture } = pane;
    const room = isNamed(part, picture) ? underName(sheet, pane.area) : pane.area;
    const drawn = { picture, look: part.look, side: part.side };
    sheet.within(soundArea(room, picture, part), (area) => {
      draw(pane, area, drawn);
    });
  }
}

const routesOf = (part: DrawnPart): DrawnRoutes | null =>
  part.drawing.kind === PartDrawingKinds.Flows ? { flows: part.drawing.drawn, slot: part.slot, side: part.side } : null;

const outputOf = (part: DrawnPart): DrawnOutput | null =>
  part.drawing.kind === PartDrawingKinds.Output ? { output: part.drawing.drawn, side: part.side } : null;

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
    for (const { picture, area } of panesOf(sheet, part.drawing.drawn, part.look)) {
      if (isNamed(part, picture)) {
        sheet.text(picture.heading, [area.x, sheet.textSize * HALF], { alpha: NAME.alpha });
      }
    }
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
    if (moment) {
      drawMoment(area, drawn, moment);
    }
  });
}
