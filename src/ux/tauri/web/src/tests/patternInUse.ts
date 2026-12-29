// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
// What the tests read of a pattern's drawing as it is used, the rows on screen, the row the cursor is on, how far the
// tab box is scrolled and the bar of the rows; and the wheel turned over them and the bar dragged.
import { CURSOR } from '../classNames';
import { describeAgain, lastAnswer } from '../bridge';
import { RoleValues } from '../generated/descriptions';
import { shownGlass } from '../shell/shownGlass';
import { cellDots, roleClass } from '../widgets/Drawing';
import { SECTION_HEADING_CLASS } from '../widgets/PlayHead';
import { ROWS_BAR } from '../widgets/RowsBar';
import { SCROLL_BLOCK, lineOf } from '../widgets/scrolling';
import { HALF } from '../widgets/sheet';
import { pointer } from './inputs';
import { gridPlace } from './layoutRules';
import { DRAWING, middle, painted } from './reading';
import { rollShades } from './rollShades';

/** The line of a drawing the middle of its cursor's outline is on; none where the cursor is not in it. */
function cursorLine(drawing: HTMLElement): number | null {
  const outline = drawing.querySelector<SVGRectElement>(`.${roleClass(RoleValues.Cursor)}`);
  const dots = (side: string) => Number(outline?.getAttribute(side));
  return outline ? Math.floor((dots('y') + dots('height') * HALF) / cellDots().down) : null;
}

/** Whether the cell or the heading the cursor is on is whole inside the tab box. */
function isCursorInView(box: HTMLElement): boolean {
  const cell = box.querySelector(`.${roleClass(RoleValues.Cursor)}`) ?? box.querySelector(`.${CURSOR} .cell`);
  const [place, room] = [cell?.getBoundingClientRect(), box.getBoundingClientRect()];
  return place !== undefined && place.top >= room.top - 1 && place.bottom <= room.bottom + 1;
}

/** The bar of the rows Rust scrolls: where its block starts and ends, as shares of its track, and whether the bar is
 * whole inside the glass, right beside the grid's right side and level with its rows; none where the page shows no such
 * bar. */
function barShown(glass: HTMLElement, drawing: HTMLElement): object | null {
  const track = glass.querySelector(`.${ROWS_BAR}`)?.getBoundingClientRect();
  const block = glass.querySelector(`.${ROWS_BAR} > .${SCROLL_BLOCK}`)?.getBoundingClientRect();
  if (!track || !block || track.height === 0) {
    return null;
  }
  const [room, rows] = [glass.getBoundingClientRect(), drawing.getBoundingClientRect()];
  const apart = track.left - gridPlace(drawing).right;
  return {
    from: (block.top - track.top) / track.height,
    to: (block.bottom - track.top) / track.height,
    is_beside_rows:
      apart >= 0 &&
      apart <= lineOf(drawing) &&
      track.right <= room.right &&
      track.top >= rows.top - 1 &&
      track.bottom <= rows.bottom + 1,
  };
}

/** The first drawing's lines and the line its cursor is on; how far down the tab box is scrolled and could be, in
 * pixels; whether the cursor is in view; and each section's heading, with how many lines it is under the top of the tab
 * box and whether the cursor is on it; the bar of the rows; and how the Roll's rows are shaded. */
export function patternShown(): object {
  const glass = shownGlass();
  const box = glass?.querySelector<HTMLElement>('.tab-box');
  const drawing = box?.querySelector<HTMLElement>(DRAWING);
  if (!glass || !box || !drawing) {
    return { error: 'the glass shows no pattern' };
  }
  const top = box.getBoundingClientRect().top;
  const headings = [...box.querySelectorAll<HTMLElement>(`.${SECTION_HEADING_CLASS}`)].map((heading) => ({
    title: heading.querySelector('.cell')?.textContent ?? '',
    lines_under_top: (heading.getBoundingClientRect().top - top) / lineOf(box),
    has_cursor: heading.classList.contains(CURSOR),
  }));
  return {
    lines: drawing.textContent.split('\n'),
    cursor_line: cursorLine(drawing),
    scrolled: box.scrollTop,
    most_scrolled: box.scrollHeight - box.clientHeight,
    is_cursor_in_view: isCursorInView(box),
    headings,
    bar: barShown(glass, drawing),
    ...rollShades(drawing),
  };
}

/** The window asked for its description again, as it sends one unasked once a key of a MIDI keyboard is played: what the
 * page shows after. */
export async function patternDescribedAgain(): Promise<object> {
  await describeAgain();
  await painted();
  return patternShown();
}

/** What asks Rust for rows has been answered: the request, and the last one that waited for its answer. */
async function answered(): Promise<object> {
  await lastAnswer;
  await painted();
  await lastAnswer;
  await painted();
  return patternShown();
}

/** The wheel turned over the middle of the pattern's drawing by a number of its lines, down where it is more than 0, in
 * turns one right after another: what the page shows after. */
export async function turnWheel(lines: number, turns: number): Promise<object> {
  const drawing = shownGlass()?.querySelector<HTMLElement>(DRAWING);
  if (!drawing) {
    return { error: 'the glass shows no drawing' };
  }
  const [clientX, clientY] = middle(drawing);
  const under = document.elementFromPoint(clientX, clientY) ?? drawing;
  const deltaY = (lines * drawing.getBoundingClientRect().height) / drawing.textContent.split('\n').length / turns;
  for (let turn = 0; turn < turns; turn += 1) {
    under.dispatchEvent(new WheelEvent('wheel', { bubbles: true, cancelable: true, clientX, clientY, deltaY }));
  }
  return answered();
}

/** The bar of the rows pressed at a share of its track, moved to another and let go, as a person clicks or drags
 * it: what the page shows after. */
export async function dragBar(from: number, to: number): Promise<object> {
  const bar = shownGlass()?.querySelector(`.${ROWS_BAR}`);
  if (!bar) {
    return { error: 'the page shows no bar of rows' };
  }
  const track = bar.getBoundingClientRect();
  const [x] = middle(bar);
  const at = (share: number) => Math.min(track.top + track.height * share, track.bottom - 1);
  const pressed = document.elementFromPoint(x, at(from)) ?? bar;
  pointer('pointerdown', pressed, x, at(from));
  if (from !== to) {
    pointer('pointermove', pressed, x, at(to));
  }
  pointer('pointerup', pressed, x, at(to));
  return answered();
}
