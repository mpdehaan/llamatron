// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
// The scroll bar of a drawing whose rows Rust scrolls, such as the piano roll's: always shown beside the rows, its block
// as long as the share of the rows on screen. The wheel over the drawing, the block dragged and a press on its track each
// ask Rust for the first row to show, at most one request at a time, so that none waits behind another.
import { useLayoutEffect, useRef } from 'preact/hooks';
import { lastAnswer, send } from '../bridge';
import { type ScrolledRows, UiUserInputKinds } from '../generated/descriptions';
import { SHAPES_CLASS } from './Drawing';
import { fitAndWatch } from './fitting';
import {
  BLOCK_LENGTH,
  BLOCK_START,
  SCROLL_BLOCK,
  SCROLL_MARK,
  TAB_FRAME,
  TRACK_LENGTH,
  TRACK_START,
  followPointerUntilLetGo,
} from './scrolling';

/** The class of the bar, which is a scroll mark that is always shown. */
export const ROWS_BAR = 'rows-bar';

/** Where on the block a press on the track puts the pointer, as a share of the block's length. */
const BLOCK_MIDDLE = 0.5;

/** The style sheet's token of the room between the rows' right side and the frame's, which the bar is moved across. */
const ROOM_BESIDE_ROWS = '--room-beside-rows';

/** The bar's track placed level with the rows, as long as they are, and right beside them, in its frame. */
function placeTrack(track: HTMLElement, layer: SVGSVGElement, { top, bottom, right }: ScrolledRows): void {
  const frame = track.parentElement;
  if (!frame) {
    return;
  }
  const [box, outer] = [layer.getBoundingClientRect(), frame.getBoundingClientRect()];
  const pixelsADot = box.height / layer.viewBox.baseVal.height;
  track.style.setProperty(TRACK_START, `${box.top - outer.top + top * pixelsADot}px`);
  track.style.setProperty(TRACK_LENGTH, `${(bottom - top) * pixelsADot}px`);
  const rowsRight = box.left + (right * box.width) / layer.viewBox.baseVal.width;
  track.style.setProperty(ROOM_BESIDE_ROWS, `${outer.right - rowsRight}px`);
}

/** The rows each bar shown was last drawn with, which the pointer's and the wheel's listeners read. */
const rowsShown = new WeakMap<Element, ScrolledRows>();

export function RowsBar({ rows }: { rows: ScrolledRows }) {
  const bar = useRef<HTMLDivElement>(null);
  const { top, bottom, right } = rows;
  useLayoutEffect(() => {
    const track = bar.current;
    const layer = track?.parentElement?.querySelector<SVGSVGElement>(`.${SHAPES_CLASS}`);
    if (!track || !layer) {
      return undefined;
    }
    return fitAndWatch(layer, () => {
      placeTrack(track, layer, rows);
    });
  }, [top, bottom, right]);
  useLayoutEffect(() => {
    if (bar.current) {
      rowsShown.set(bar.current, rows);
    }
  });
  const share = (count: number) => `calc(100% * ${count / rows.count})`;
  const block = { [BLOCK_START]: share(rows.first), [BLOCK_LENGTH]: share(rows.shown) };
  return (
    <div class={`${SCROLL_MARK} ${ROWS_BAR}`} style={block} ref={bar}>
      <div class={SCROLL_BLOCK} />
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
function showFrom(first: number, { shown, count }: ScrolledRows): void {
  wanted = Math.min(Math.max(Math.round(first), 0), Math.max(count - shown, 0));
  askRows();
}

/** The part of a row the wheel was turned by and not yet scrolled, dropped where the wheel turns the other way. */
let turned = 0;

/** The wheel over a drawing whose rows Rust scrolls: its rows scrolled as far as the wheel turned. */
export function scrollRowsByWheel(event: WheelEvent): void {
  const frame = event.target instanceof Element ? event.target.closest(`.${TAB_FRAME}`) : null;
  const bar = frame?.querySelector<HTMLElement>(`:scope > .${ROWS_BAR}`);
  const rows = bar && rowsShown.get(bar);
  if (!bar || !rows || event.ctrlKey) {
    return;
  }
  event.preventDefault();
  const pixelsARow = bar.clientHeight / Math.max(rows.shown, 1);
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

/** Start dragging the bar's block, a press on its track putting the block's middle under the pointer first; false where
 * the press is on no such bar. */
export function dragRowsBar(event: PointerEvent): boolean {
  const bar = event.target instanceof Element ? event.target.closest<HTMLElement>(`.${ROWS_BAR}`) : null;
  const rows = bar && rowsShown.get(bar);
  if (!bar || !rows) {
    return false;
  }
  const isOnBlock = event.target !== bar;
  const track = bar.getBoundingClientRect();
  const rowAt = (y: number) => ((y - track.top) / track.height) * rows.count;
  const pressed = rowAt(event.clientY);
  const start = isOnBlock ? rows.first : pressed - rows.shown * BLOCK_MIDDLE;
  if (!isOnBlock) {
    showFrom(start, rows);
  }
  followPointerUntilLetGo((moved) => {
    showFrom(start + rowAt(moved.clientY) - pressed, rows);
  });
  return true;
}
