// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
// One picture of an instrument's part drawn on a sheet by its kind: its lines of level and its marks, its curves, and
// over them what moves, which is where the note that sounds now is, and the point that goes along a path.
import {
  type PartCurve,
  PartCurveRoleValues,
  PartCurveShapeValues,
  type PartPicture,
  PartPictureKindKinds,
  type PartPictureMoment,
} from '../generated/descriptions';
import { HALF, TWICE, type Place, type Sheet, type Stroke } from './sheet';

/** How a part is drawn: without marks where it shares a tile with others; large, beside its settings; and on the dark
 * ground of the panel or of the chosen tile. */
export type PartLook = { isPlain: boolean; isLarge: boolean; isOnDark: boolean };
/** How one of its pictures is drawn: with its own curve in amber too. */
export type PictureLook = PartLook & { isAmber: boolean };

/** What of a picture moves: where the note that sounds now is on it, and the time that a point along a path has gone,
 * in milliseconds. */
export type Movement = { moment: PartPictureMoment | undefined; milliseconds: number };

/** The parts a picture's width and its height are counted in: the drawings' own measure. */
type Side = { side: number };

/** Everything that drawing one picture needs beside its sheet. */
export type DrawnPicture = { picture: PartPicture; look: PictureLook } & Side;

/** The room under a picture for the texts of its marks, and where the middle of those texts is over the sheet's end, in
 * the sheet's own type sizes. */
const FOOT_ROOM = 1.36;
const FOOT_TEXT = 0.5;
/** The room over the curves, in pixels, so that a line at the top is whole. */
const TOP_ROOM = 5;
/** The strength of the texts along the foot, of a caption, of a point's own text and of a picture's name. */
const MARK_TEXT = 0.62;
const CAPTION_TEXT = 0.75;
const POINT_TEXT = 0.95;
/** The lines behind the curves. */
const MARK_LINE = { named: 0.3, bare: 0.13 };
const BASE_LINE = 0.4;
const LEVEL_LINE = 0.13;
const FOOT_LINE = { alpha: 0.5, width: 0.8 };
/** The lines of the curves by what they show, and a part's own in a narrow room. */
const OWN_LINE = { alpha: 1, width: 2.3 };
const NARROW_LINE = { alpha: 1, width: 1.6 };
const NARROW_ROOM = 120;
const DASH = 3;
const COMPARED_LINE = { alpha: 0.55, width: 1, dash: [DASH, DASH] };
const PASSED_LINE = { alpha: 0.42, width: 0.9 };
/** The shades under a curve and about a line for nothing. */
const FOOT_SHADE = { from: 0.42, to: 0.05 };
const BASE_SHADE = { from: 0.42, to: 0.04 };
const BODY_SHADE = { from: 0.95, to: 0.5 };
/** The bars of a sound's harmonics: the first ones wider, so that they are counted. */
const HARMONIC = { least: 0.3, more: 0.65, wide: 2.2, narrow: 1, first: 12 };
/** The bars of echoes: how the height follows the level, the room over them for their numbers, their widths, how strong
 * they are, and how many have a number, beside them. */
const ECHO = { curve: 0.6, over: 24, wide: 9, narrow: 4, least: 0.35, more: 0.65, bright: 0.4, numbered: 4, inset: 6 };
/** The bands of a tail from its darkest frequencies to its brightest, their inset past the bar of the sound itself, and
 * that bar. */
const BAND_SHADES = [{ alpha: 0.24 }, { alpha: 0.42 }, { alpha: 0.9 }];
const BAND = { inset: 5, height: 0.92 };
const SOUND_BAR = { left: 2.5, width: 2.2, height: 0.94 };
/** A surface: how far its back is to the left, how deep its floor is, how much taller than its room its curves are; the
 * strength of its curves from the back to the front, the ground under each; and the curve of this moment. */
const SURFACE = { over: 0.16, deep: 0.6, tall: 1.15, inset: 3, back: 0.3, front: 0.5 };
const SURFACE_GROUND = { from: 0.96, to: 0.7 };
const MOMENT_ROW = { alpha: 1, width: 2.6, isRaised: true };
/** The ring of a point marked on a picture, the text beside it, and a moving point. */
const RING = { large: 5.5, small: 4, width: 2 };
const POINT_BESIDE = { across: 11, over: 9, scale: 1.08 };
const MOVING_POINT = { large: 5, small: 3.6 };
/** A path: its own thin line, its last part bright up to its point, how long that is, where the point starts, and the
 * room left round it. */
const PATH_LINE = { alpha: 0.3, width: 0.8 };
const PATH_TRAIL = { share: 0.06, large: 2.2, small: 1.4 };
const PATH_POINT = { large: 6, small: 2.6, start: 0.62 };
const PATH_ROOM = { large: 14, small: 1.5 };

/** The height of a sheet's line for nothing or its foot: over the texts of the marks, or its end where it has none. */
export const footOf = (sheet: Sheet, isPlain: boolean) =>
  isPlain ? sheet.height - 1 : sheet.height - sheet.textSize * FOOT_ROOM;

const markTextAt = (sheet: Sheet) => sheet.height - sheet.textSize * FOOT_TEXT;

/** Where a picture's points are on a sheet with a foot. */
function placer({ picture, look, side }: DrawnPicture, sheet: Sheet) {
  const foot = footOf(sheet, look.isPlain);
  const from = picture.kind.kind === PartPictureKindKinds.Curves && picture.base === null ? TOP_ROOM : 1;
  const down = (place: number) => from + (place / side) * (foot - from);
  const at = ([across, height]: [number, number]): Place => [(across / side) * sheet.width, down(height)];
  return { foot, down, at };
}

/** The lines of the marks from a picture's top to its foot, with their texts under it, or its caption in their place. */
function drawMarks(sheet: Sheet, { picture, side }: DrawnPicture, foot: number): void {
  for (const { across, text } of picture.marks) {
    const x = (across / side) * sheet.width;
    sheet.hair([x, 0], [x, foot], text === '' ? MARK_LINE.bare : MARK_LINE.named);
    if (picture.caption === null) {
      sheet.text(text, [x, markTextAt(sheet)], { alpha: MARK_TEXT, align: 'center' });
    }
  }
  sheet.text(picture.caption ?? '', [0, markTextAt(sheet)], { alpha: CAPTION_TEXT });
  sheet.hair([0, foot], [sheet.width, foot], FOOT_LINE.alpha, FOOT_LINE.width);
}

/** The bars of harmonics, stronger for a louder one. */
function drawHarmonics(sheet: Sheet, places: Place[], foot: number, isAmber: boolean): void {
  places.forEach((place, at) => {
    const level = Math.max(0, 1 - place[1] / foot);
    const width = at < HARMONIC.first ? HARMONIC.wide : HARMONIC.narrow;
    const line = { alpha: HARMONIC.least + HARMONIC.more * level, width, isAmber: isAmber && level > 0 };
    sheet.line([[place[0], foot], place], line);
  });
}

/** The line of a part's own curve on a sheet: thinner in a narrow room. */
function ownLine(sheet: Sheet, isAmber: boolean): Stroke {
  const line = sheet.width < NARROW_ROOM ? NARROW_LINE : OWN_LINE;
  return { ...line, isRaised: true, isAmber };
}

/** A part's own curve with the shade under it or about its line for nothing. */
function drawOwn(sheet: Sheet, drawn: DrawnPicture, places: Place[], shape: PartCurve['shape']): void {
  const { foot, down } = placer(drawn, sheet);
  const { isAmber } = drawn.look;
  if (shape === PartCurveShapeValues.FilledToFoot) {
    sheet.shadeUnder(places, foot, FOOT_SHADE, isAmber);
  } else if (shape === PartCurveShapeValues.FilledToBase) {
    const level = down(drawn.picture.base ?? drawn.side);
    sheet.shadeAbout(places, [level, foot - level], BASE_SHADE, isAmber);
  }
  sheet.line(places, ownLine(sheet, isAmber));
}

function drawCurve(sheet: Sheet, drawn: DrawnPicture, curve: PartCurve): void {
  const { foot, at } = placer(drawn, sheet);
  const places = curve.points.map(at);
  if (curve.shape === PartCurveShapeValues.Bars) {
    drawHarmonics(sheet, places, foot, drawn.look.isAmber);
  } else if (curve.shape === PartCurveShapeValues.Marks) {
    places.forEach((place) => {
      sheet.dot(place, RING.small, drawn.look.isAmber);
    });
  } else if (curve.role === PartCurveRoleValues.Own) {
    drawOwn(sheet, drawn, places, curve.shape);
  } else {
    sheet.line(places, curve.role === PartCurveRoleValues.Compared ? COMPARED_LINE : PASSED_LINE);
  }
}

/** A ring at a point with a text beside it, on the side of it that has the room. */
function drawPoint(sheet: Sheet, look: PictureLook, [x, y]: Place, text: string): void {
  sheet.ring([x, y], look.isLarge ? RING.large : RING.small, RING.width, look.isAmber);
  const { across, over, scale } = POINT_BESIDE;
  const isAtLeft = x + across + sheet.widthOf(text, scale) > sheet.width;
  const place: Place = [isAtLeft ? x - across : x + across, Math.max(sheet.textSize * HALF, y - over)];
  const lettering = { alpha: POINT_TEXT, align: isAtLeft ? 'right' : 'left', isAmber: look.isAmber, scale } as const;
  sheet.text(text, place, lettering);
}

/** Curves over one another; the part's own left out where the note that sounds now is drawn in its place. */
function drawCurves(sheet: Sheet, drawn: DrawnPicture, isMoved: boolean): void {
  const { picture, look } = drawn;
  const { foot, down, at } = placer(drawn, sheet);
  for (const level of picture.levels) {
    sheet.hair([0, down(level)], [sheet.width, down(level)], LEVEL_LINE);
  }
  if (picture.base !== null) {
    sheet.hair([0, down(picture.base)], [sheet.width, down(picture.base)], BASE_LINE);
  }
  const points = isMoved || look.isPlain ? [] : picture.points;
  const curves = picture.curves.filter(({ role }) => !isMoved || role !== PartCurveRoleValues.Own);
  curves.forEach((curve) => {
    drawCurve(sheet, drawn, curve);
  });
  points.forEach(({ across, down: height, text }) => {
    drawPoint(sheet, look, at([across, height]), text);
  });
  if (!look.isPlain) {
    drawMarks(sheet, drawn, foot);
  }
}

/** Two edges of a sound's level filled between them. */
function drawOutline(sheet: Sheet, drawn: DrawnPicture): void {
  const { foot, at } = placer(drawn, sheet);
  const [top = [], under = []] = drawn.picture.curves.map(({ points }) => points.map(at));
  if (!drawn.look.isPlain) {
    drawMarks(sheet, drawn, foot);
  }
  sheet.hair([0, foot * HALF], [sheet.width, foot * HALF], BASE_LINE);
  sheet.body([...top, ...[...under].reverse()], foot, BODY_SHADE, drawn.look.isAmber);
}

/** Echoes as bars from the foot, the first of them numbered where they are drawn large. */
function drawEchoes(sheet: Sheet, drawn: DrawnPicture): void {
  const { picture, look, side } = drawn;
  const { foot } = placer(drawn, sheet);
  const across = (place: number) => ECHO.inset + (place / side) * (sheet.width - TWICE * ECHO.inset);
  drawMarks(sheet, drawn, foot);
  for (const { role, points } of picture.curves) {
    const isAmber = look.isAmber && role === PartCurveRoleValues.Own;
    points.forEach(([place, down], at) => {
      const level = 1 - down / side;
      const height = level ** ECHO.curve * (foot - ECHO.over);
      const width = look.isLarge ? ECHO.wide : ECHO.narrow;
      const x = across(place);
      const bar = { x: x - width * HALF, y: foot - height, width, height };
      sheet.box(bar, ECHO.least + ECHO.more * level ** ECHO.bright, { isRaised: true, isAmber });
      if (look.isLarge && role === PartCurveRoleValues.Own && at < ECHO.numbered) {
        const beside: Place = [x + width, Math.max(foot - height, sheet.textSize * HALF)];
        sheet.text(String(at + 1), beside, { alpha: POINT_TEXT, isAmber });
      }
    });
  }
}

/** A tail's bands of frequencies, each mirrored about the middle, after the bar of the sound itself. */
function drawBands(sheet: Sheet, drawn: DrawnPicture): void {
  const { picture, side } = drawn;
  const { foot } = placer(drawn, sheet);
  const middle = foot * HALF;
  drawMarks(sheet, drawn, foot);
  sheet.hair([0, middle], [sheet.width, middle], BASE_LINE);
  const bar = middle * SOUND_BAR.height;
  sheet.box({ x: SOUND_BAR.left, y: middle - bar, width: SOUND_BAR.width, height: TWICE * bar }, 1, { isRaised: true });
  picture.curves.forEach(({ points }, at) => {
    const over = points.map(([across, down]): Place => {
      const height = (1 - down / side) * middle * BAND.height;
      return [BAND.inset + (across / side) * (sheet.width - BAND.inset), height];
    });
    const above = over.map(([x, height]): Place => [x, middle - height]);
    const under = [...over].reverse().map(([x, height]): Place => [x, middle + height]);
    sheet.fill([...above, ...under], BAND_SHADES[at]?.alpha ?? 1);
  });
}

/** Where the curves of a surface are, by the number of each from the back, and the width of each. */
function surfacePlacer(sheet: Sheet, { picture, side }: DrawnPicture, foot: number) {
  const last = Math.max(1, picture.curves.length - 1);
  const [over, deep] = [sheet.width * SURFACE.over, foot * SURFACE.deep];
  const [wide, tall] = [sheet.width - over - SURFACE.inset, (foot - deep) * SURFACE.tall];
  const row = (at: number): Place[] => {
    const share = at / last;
    const [left, floor] = [1 + over * (1 - share), foot - deep * (1 - share)];
    const points = picture.curves[at]?.points ?? [];
    return points.map(([across, down]) => [left + (across / side) * wide, floor - (1 - down / side) * tall]);
  };
  const floorOf = (at: number) => foot - deep * (1 - at / last);
  return { row, floorOf, wide, tall, last };
}

/** A curve at each of many moments, one behind another, the first at the back, each covering those behind it. */
function drawSurface(sheet: Sheet, drawn: DrawnPicture): void {
  const { picture, side } = drawn;
  const { foot } = placer(drawn, sheet);
  const { row, floorOf, wide, tall, last } = surfacePlacer(sheet, drawn, foot);
  picture.curves.forEach((_, at) => {
    const places = row(at);
    const [first, end] = [places[0], places.at(-1)];
    const floor = floorOf(at);
    if (first && end) {
      sheet.cover([[first[0], floor], ...places, [end[0], floor]], [floor - tall, floor], SURFACE_GROUND);
    }
    const share = at / last;
    sheet.line(places, { alpha: SURFACE.back + SURFACE.front * share, width: 1, isAmber: false });
  });
  const { isLarge } = drawn.look;
  const captionAt = isLarge ? sheet.textSize * HALF : markTextAt(sheet);
  sheet.text(picture.caption ?? '', [sheet.width - 1, captionAt], { alpha: CAPTION_TEXT, align: 'right' });
  for (const { across, text } of isLarge ? picture.marks : []) {
    sheet.text(text, [1 + (across / side) * wide, markTextAt(sheet)], { alpha: MARK_TEXT, align: 'center' });
  }
}

/** The places of a path's points about a middle, as wide as they are high. */
function pathPlaces(sheet: Sheet, { picture, look, side }: DrawnPicture): Place[] {
  const room = look.isLarge ? PATH_ROOM.large : PATH_ROOM.small;
  const under = look.isLarge ? sheet.textSize * FOOT_ROOM : 0;
  const size = Math.max(1, Math.min(sheet.width, sheet.height - under) - TWICE * room);
  const [left, top] = [(sheet.width - size) * HALF, (sheet.height - under - size) * HALF];
  const points = picture.curves[0]?.points ?? [];
  return points.map(([across, down]) => [left + (across / side) * size, top + (down / side) * size]);
}

/** A path that a point goes along, its time round written under it where it is large. */
function drawPath(sheet: Sheet, drawn: DrawnPicture): void {
  sheet.line(pathPlaces(sheet, drawn), PATH_LINE);
  if (drawn.look.isLarge) {
    const middle: Place = [sheet.width * HALF, markTextAt(sheet)];
    sheet.text(drawn.picture.caption ?? '', middle, { alpha: CAPTION_TEXT, align: 'center' });
  }
}

/** The point of a path where it is at a time, and the way it came. */
function movePath(sheet: Sheet, drawn: DrawnPicture, round: number, milliseconds: number): void {
  const places = pathPlaces(sheet, drawn);
  const { isLarge, isAmber } = drawn.look;
  const count = places.length;
  const at = Math.floor((PATH_POINT.start + milliseconds / round) * count) % count;
  const length = Math.round(count * PATH_TRAIL.share);
  const trail = Array.from({ length: length + 1 }, (_, back) => places[(at - length + back + count) % count]);
  const width = isLarge ? PATH_TRAIL.large : PATH_TRAIL.small;
  sheet.line(
    trail.flatMap((place) => (place ? [place] : [])),
    { alpha: 1, width, isRaised: true, isAmber },
  );
  const place = places[at];
  if (place) {
    sheet.dot(place, isLarge ? PATH_POINT.large : PATH_POINT.small, isAmber);
  }
}

/** Whether a picture has a point that moves without any sound. */
export const isPath = ({ kind }: PartPicture) => kind.kind === PartPictureKindKinds.Path;

/** What of a picture stays as it is until its settings change; `isMoved`, whether the note that sounds now is drawn in
 * place of the part's own curve. */
export function drawStill(sheet: Sheet, drawn: DrawnPicture, isMoved: boolean): void {
  switch (drawn.picture.kind.kind) {
    case PartPictureKindKinds.Curves:
      drawCurves(sheet, drawn, isMoved);
      return;
    case PartPictureKindKinds.Surface:
      drawSurface(sheet, drawn);
      return;
    case PartPictureKindKinds.Bands:
      drawBands(sheet, drawn);
      return;
    case PartPictureKindKinds.Echoes:
      drawEchoes(sheet, drawn);
      return;
    case PartPictureKindKinds.Outline:
      drawOutline(sheet, drawn);
      return;
    case PartPictureKindKinds.Path:
      drawPath(sheet, drawn);
  }
}

/** Where the note that sounds now is on a picture. */
function drawMoment(sheet: Sheet, drawn: DrawnPicture, moment: PartPictureMoment): void {
  const { foot, at } = placer(drawn, sheet);
  const { picture } = drawn;
  const look = { ...drawn.look, isAmber: drawn.look.isOnDark };
  if (moment.row !== null) {
    sheet.line(surfacePlacer(sheet, drawn, foot).row(moment.row), { ...MOMENT_ROW, isAmber: look.isAmber });
    return;
  }
  if (moment.curve.length > 0) {
    const shape = picture.curves.at(-1)?.shape ?? PartCurveShapeValues.Line;
    drawOwn(sheet, { ...drawn, look }, moment.curve.map(at), shape);
  }
  if (moment.point) {
    const place = at(moment.point);
    if (moment.text !== null) {
      drawPoint(sheet, look, place, moment.text);
    } else {
      sheet.dot(place, look.isLarge ? MOVING_POINT.large : MOVING_POINT.small, look.isAmber);
    }
  }
}

/** What of a picture moves, over what stays. */
export function drawMovement(sheet: Sheet, drawn: DrawnPicture, { moment, milliseconds }: Movement): void {
  const { kind } = drawn.picture;
  if (kind.kind === PartPictureKindKinds.Path) {
    movePath(sheet, drawn, kind.round_milliseconds, milliseconds);
  } else if (moment) {
    drawMoment(sheet, drawn, moment);
  }
}
