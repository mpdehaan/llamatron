// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
// The routes of the Mod Matrix drawn on a sheet: a band from what each reads to what it moves, as thick as its Amount,
// a ring with a name on one that has a Via, the names at both sides where there is room, and over them each band
// brighter while what it reads is high.
import type { FlowEnd, RouteFlow, RouteFlows } from '../generated/descriptions';
import { HALF, TWICE, type Sheet } from './sheet';

/** The routes to draw: large, beside the Mod Matrix's table; the slot that the cursor is on, in amber; and the parts the
 * drawing's height is counted in. */
export type DrawnRoutes = { flows: RouteFlows; isLarge: boolean; slot: number | null; side: number };

/** The strengths of a band from what it reads to what it moves, of its edge, and those of the band at the cursor. */
const BAND = { from: 0.62, to: 0.37, edge: 0.55 };
const CURSOR_BAND = { from: 0.95, to: 0.6, edge: 0.55 };
/** The names' strength, their size where they are large, the room from a name to the bands, and the least room between
 * the names that is left for the bands. */
const NAME = { alpha: 0.95, scale: 1.12, room: 9, beside: 6 };
const LEAST_BANDS = 70;
/** The mark at each end of a band, its width in pixels, and where bands without names end. */
const END_MARK = 3;
/** The ring of a Via, and how far its name is over it. */
const RING = { large: 6, small: 4, width: 1.6, over: 13 };
/** The room of the bands on a sheet, and whether the names are at its sides. */
type BandRoom = { left: number; right: number; isNamed: boolean; scale: number };

const nameOf = (end: FlowEnd, isLarge: boolean) => (isLarge ? end.name : end.short_name);

function roomOf(sheet: Sheet, { flows, isLarge }: DrawnRoutes): BandRoom {
  const scale = isLarge ? NAME.scale : 1;
  const widest = (ends: FlowEnd[]) => Math.max(0, ...ends.map((end) => sheet.widthOf(nameOf(end, isLarge), scale)));
  const [before, after] = [widest(flows.sources), widest(flows.destinations)];
  const isNamed = (isLarge || flows.is_named_on_tile) && sheet.width - before - after > LEAST_BANDS;
  const left = isNamed ? before + NAME.room : END_MARK;
  const right = sheet.width - (isNamed ? after + NAME.room : END_MARK);
  return { left, right, isNamed, scale };
}

function drawBand(
  sheet: Sheet,
  { side, slot }: DrawnRoutes,
  { left, right }: BandRoom,
  flow: RouteFlow,
  alpha: number,
): void {
  const down = (place: number) => (place / side) * sheet.height;
  const isAmber = slot === flow.slot;
  const shade = isAmber ? CURSOR_BAND : BAND;
  const [from, to, edge] = [shade.from * alpha, shade.to * alpha, shade.edge * alpha];
  sheet.band([left, right], [down(flow.from), down(flow.to)], down(flow.thickness), { from, to, edge, isAmber });
}

export function drawRoutes(sheet: Sheet, drawn: DrawnRoutes): void {
  const { flows, isLarge, side } = drawn;
  const room = roomOf(sheet, drawn);
  const { left, right, isNamed, scale } = room;
  const down = (place: number) => (place / side) * sheet.height;
  for (const flow of flows.flows) {
    drawBand(sheet, drawn, room, flow, 1);
    const [half, isAmber] = [down(flow.thickness) * HALF, drawn.slot === flow.slot];
    for (const [x, middle] of [
      [left - END_MARK, down(flow.from)],
      [right, down(flow.to)],
    ] as const) {
      sheet.box({ x, y: middle - half, width: END_MARK, height: TWICE * half }, 1, { isAmber });
    }
  }
  if (isNamed) {
    for (const end of flows.sources) {
      const name = nameOf(end, isLarge);
      sheet.text(name, [left - NAME.beside, down(end.middle)], { alpha: NAME.alpha, align: 'right', scale });
    }
    for (const end of flows.destinations) {
      sheet.text(nameOf(end, isLarge), [right + NAME.beside, down(end.middle)], { alpha: NAME.alpha, scale });
    }
  }
  for (const flow of flows.flows) {
    if (flow.via !== null) {
      const [x, y] = [(left + right) * HALF, down((flow.from + flow.to) * HALF)];
      sheet.ring([x, y], isLarge ? RING.large : RING.small, RING.width);
      const over = Math.max(sheet.textSize * HALF, y - RING.over - down(flow.thickness) * HALF * HALF);
      if (isNamed) {
        sheet.text(flow.via, [x, over], { alpha: NAME.alpha, align: 'center', scale });
      }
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
