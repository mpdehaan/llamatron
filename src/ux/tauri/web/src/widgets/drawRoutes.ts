// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
// The routes of the Mod Matrix drawn on a sheet: a band from what each reads to what it moves, as thick as its Amount,
// a ring on one that has a Via with its name where there is room, the names at both sides, and over them each band brighter
// while what it reads is high.
import type { FlowEnd, RouteFlow, RouteFlows } from '../generated/descriptions';
import { HALF, TWICE, type Sheet } from './sheet';

/** The routes to draw; the slot that the cursor is on, whose band is the darkest; and the parts the drawing's height is
 * counted in. */
export type DrawnRoutes = { flows: RouteFlows; slot: number | null; side: number };

/** The strengths of a band from what it reads to what it moves, of its edge, and those of the band at the cursor. */
const BAND = { from: 0.62, to: 0.37, edge: 0.55 };
const CURSOR_BAND = { from: 0.95, to: 0.6, edge: 0.55 };
/** The names' strength, the room from the edge of the sheet or from a name to the bands, how high the line of a name is in
 * its type sizes, and the least width between the names that is left for the bands. */
const NAME = { alpha: 0.95, room: 9, beside: 6, line: 1.05 };
const LEAST_BANDS = 24;
/** The mark at each end of a band, its width in pixels. */
const END_MARK = 3;
/** The ring of a Via, and how far its name is over it beside a name of the sheet's own size. */
const RING = { radius: 4, width: 1.6, over: 13 };
/** The room of the bands on a sheet between the names, and how large the names are against the sheet's own size. */
type BandRoom = { left: number; right: number; scale: number };

/** The room from a name to the one under it where they are the closest, in the parts the drawing's height is counted
 * in. */
function closestLines({ flows, side }: DrawnRoutes): number {
  const apart = (ends: FlowEnd[]) => ends.slice(1).map(({ middle }, at) => middle - (ends[at]?.middle ?? 0));
  return Math.min(side, ...apart(flows.sources), ...apart(flows.destinations));
}

/** The names as large as their lines and the bands between the widest of them leave the room for, up to the sheet's own
 * size. */
function roomOf(sheet: Sheet, drawn: DrawnRoutes): BandRoom {
  const { sources, destinations } = drawn.flows;
  const widest = (ends: FlowEnd[]) => Math.max(0, ...ends.map((end) => sheet.widthOf(end.name)));
  const [before, after] = [widest(sources), widest(destinations)];
  const byHeight = ((closestLines(drawn) / drawn.side) * sheet.height) / (sheet.textSize * NAME.line);
  const byWidth = (sheet.width - TWICE * NAME.room - LEAST_BANDS) / (before + after);
  const scale = Math.min(1, byHeight, byWidth);
  return { left: before * scale + NAME.room, right: sheet.width - after * scale - NAME.room, scale };
}

function drawBand(
  sheet: Sheet,
  { side, slot }: DrawnRoutes,
  { left, right }: BandRoom,
  flow: RouteFlow,
  alpha: number,
): void {
  const down = (place: number) => (place / side) * sheet.height;
  const shade = slot === flow.slot ? CURSOR_BAND : BAND;
  const [from, to, edge] = [shade.from * alpha, shade.to * alpha, shade.edge * alpha];
  sheet.band([left, right], [down(flow.from), down(flow.to)], down(flow.thickness), { from, to, edge });
}

export function drawRoutes(sheet: Sheet, drawn: DrawnRoutes): void {
  const { flows, side } = drawn;
  const room = roomOf(sheet, drawn);
  const { left, right, scale } = room;
  const lettering = { alpha: NAME.alpha, scale };
  const down = (place: number) => (place / side) * sheet.height;
  for (const flow of flows.flows) {
    drawBand(sheet, drawn, room, flow, 1);
    const half = down(flow.thickness) * HALF;
    for (const [x, middle] of [
      [left - END_MARK, down(flow.from)],
      [right, down(flow.to)],
    ] as const) {
      sheet.box({ x, y: middle - half, width: END_MARK, height: TWICE * half }, 1);
    }
  }
  for (const { name, middle } of flows.sources) {
    sheet.text(name, [left - NAME.beside, down(middle)], { ...lettering, align: 'right' });
  }
  for (const { name, middle } of flows.destinations) {
    sheet.text(name, [right + NAME.beside, down(middle)], lettering);
  }
  for (const flow of flows.flows) {
    if (flow.via !== null) {
      const [x, y] = [(left + right) * HALF, down((flow.from + flow.to) * HALF)];
      sheet.ring([x, y], RING.radius, RING.width);
      const over = y - RING.over * scale - down(flow.thickness) * HALF * HALF;
      const line = Math.max(sheet.textSize * scale * HALF, over);
      sheet.text(flow.via, [x, line], { ...lettering, align: 'center' });
    }
  }
}

/** Each band brighter by how high what its slot reads is now, in the parts that the drawing's height is counted in. */
export function drawRouteLevels(sheet: Sheet, drawn: DrawnRoutes, levels: number[]): void {
  const room = roomOf(sheet, drawn);
  drawn.flows.flows.forEach((flow) => {
    const level = (levels[flow.slot] ?? 0) / drawn.side;
    if (level > 0) {
      drawBand(sheet, drawn, room, flow, level);
    }
  });
}
