// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
// The map of all the rows of a drawing whose rows Rust scrolls, such as the piano roll's, right beside the rows on
// screen. The wheel over the drawing, a drag of the map's light part and a press beside that part each ask Rust for the
// first row to show, at most one request at a time, so that none waits behind another.
import { useLayoutEffect, useRef } from 'preact/hooks';
import { lastAnswer, send } from '../bridge';
import { type RowsMap as RowsMapShown, UiUserInputKinds } from '../generated/descriptions';
import { cellDots, LayerShapes, SHAPES_CLASS } from './Drawing';
import { fitAndWatch } from './fitting';
import { TAB_FRAME, followPointerUntilLetGo } from './scrolling';

/** The class of the map. */
export const ROWS_MAP = 'rows-map';

/** Where in the light part a press beside it puts the pointer, as a share of the part's length. */
const PART_MIDDLE = 0.5;

/** The style sheet's token of a name's row: the share of the map's height down to the row's foot. */
const NAME_FOOT = '--name-foot';

/** The map placed level with the rows, as tall as they are, at its own dot across, in its frame. */
function placeMap(map: HTMLElement, layer: SVGSVGElement, rows: RowsMapShown): void {
  const frame = map.parentElement;
  if (!frame) {
    return;
  }
  const [box, outer] = [layer.getBoundingClientRect(), frame.getBoundingClientRect()];
  const down = box.height / layer.viewBox.baseVal.height;
  const across = box.width / layer.viewBox.baseVal.width;
  map.style.top = `${box.top - outer.top + rows.top * down}px`;
  map.style.height = `${(rows.bottom - rows.top) * down}px`;
  map.style.left = `${box.left - outer.left + rows.left * across}px`;
  map.style.width = `${rows.width * across}px`;
}

/** The rows each map shown was last drawn with, which the pointer's and the wheel's listeners read. */
const rowsShown = new WeakMap<Element, RowsMapShown>();

export function RowsMap({ rows }: { rows: RowsMapShown }) {
  const shown = useRef<HTMLDivElement>(null);
  const { top, bottom, left, width, count } = rows;
  useLayoutEffect(() => {
    const map = shown.current;
    const layer = map?.parentElement?.querySelector<SVGSVGElement>(`.${SHAPES_CLASS}`);
    if (!map || !layer) {
      return undefined;
    }
    return fitAndWatch(layer, () => {
      placeMap(map, layer, rows);
    });
  }, [top, bottom, left, width]);
  useLayoutEffect(() => {
    if (shown.current) {
      rowsShown.set(shown.current, rows);
    }
  });
  const view = `0 0 ${width} ${count * cellDots().down}`;
  return (
    <div class={ROWS_MAP} ref={shown}>
      <svg class={SHAPES_CLASS} viewBox={view} preserveAspectRatio="none" aria-hidden="true">
        <LayerShapes primitives={rows.shapes} />
      </svg>
      {rows.names.map(({ row, name }) => (
        <span style={{ [NAME_FOOT]: (row + 1) / count }}>{name}</span>
      ))}
    </div>
  );
}

/** The first row last asked of Rust and not yet asked for, and whether an answer is awaited. */
let wanted: number | null = null;
let isWaiting = false;
/** The first row last asked for, which a turn of the wheel before its answer goes on from. */
let asked: number | null = null;

function askRows(): void {
  if (wanted === null || isWaiting) {
    return;
  }
  asked = wanted;
  wanted = null;
  isWaiting = true;
  send({ kind: UiUserInputKinds.Rows, first: asked });
  void lastAnswer.then(() => {
    isWaiting = false;
    asked = null;
    askRows();
  });
}

/** Ask for a row to be the first on screen, or the nearest to it that leaves no room under the last. */
function showFrom(first: number, { shown, count }: RowsMapShown): void {
  wanted = Math.min(Math.max(Math.round(first), 0), Math.max(count - shown, 0));
  askRows();
}

/** The part of a row the wheel was turned by and not yet scrolled, dropped where the wheel turns the other way. */
let turned = 0;

/** The wheel over a drawing whose rows Rust scrolls: its rows scrolled as far as the wheel turned. */
export function scrollRowsByWheel(event: WheelEvent): void {
  const frame = event.target instanceof Element ? event.target.closest(`.${TAB_FRAME}`) : null;
  const map = frame?.querySelector<HTMLElement>(`:scope > .${ROWS_MAP}`);
  const rows = map && rowsShown.get(map);
  if (!map || !rows || event.ctrlKey) {
    return;
  }
  event.preventDefault();
  const pixelsARow = map.clientHeight / Math.max(rows.shown, 1);
  const rowsAUnit: Record<number, number> = {
    [WheelEvent.DOM_DELTA_PIXEL]: 1 / Math.max(pixelsARow, 1),
    [WheelEvent.DOM_DELTA_LINE]: 1,
    [WheelEvent.DOM_DELTA_PAGE]: rows.shown,
  };
  const rowsTurned = event.deltaY * (rowsAUnit[event.deltaMode] ?? 1);
  turned = turned * rowsTurned < 0 ? rowsTurned : turned + rowsTurned;
  const whole = Math.trunc(turned);
  if (whole !== 0) {
    turned -= whole;
    showFrom((wanted ?? asked ?? rows.first) + whole, rows);
  }
}

/** Start dragging the map's light part, a press beside it putting its middle under the pointer first; false where the
 * press is on no map. */
export function dragRowsMap(event: PointerEvent): boolean {
  const map = event.target instanceof Element ? event.target.closest<HTMLElement>(`.${ROWS_MAP}`) : null;
  const rows = map && rowsShown.get(map);
  if (!map || !rows) {
    return false;
  }
  const box = map.getBoundingClientRect();
  const rowAt = (y: number) => ((y - box.top) / box.height) * rows.count;
  const pressed = rowAt(event.clientY);
  const isOnPart = pressed >= rows.first && pressed < rows.first + rows.shown;
  const start = isOnPart ? rows.first : pressed - rows.shown * PART_MIDDLE;
  if (!isOnPart) {
    showFrom(start, rows);
  }
  followPointerUntilLetGo((moved) => {
    showFrom(start + rowAt(moved.clientY) - pressed, rows);
  });
  return true;
}
