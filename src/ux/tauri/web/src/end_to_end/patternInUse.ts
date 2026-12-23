// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
// What the tests read of a pattern's Roll and Grid as they are used: the rows on screen, the row the cursor is on, and
// how far the tab box is scrolled.
import { CURSOR } from '../classNames';
import { RoleValues } from '../generated/descriptions';
import { cellDots, roleClass } from '../widgets/Drawing';
import { SECTION_HEADING_CLASS } from '../widgets/PlayHead';
import { lineOf } from '../widgets/scrolling';
import { shownGlass } from './layoutRules';
import { DRAWING } from './reading';

/** The line of a drawing its cursor's outline is on; none where the cursor is not in it. */
function cursorLine(drawing: HTMLElement): number | null {
  const outline = drawing.querySelector<SVGRectElement>(`.${roleClass(RoleValues.Cursor)}`);
  return outline ? Math.floor(Number(outline.getAttribute('y')) / cellDots().down) : null;
}

/** Whether the cell or the heading the cursor is on is whole inside the tab box. */
function isCursorInView(box: HTMLElement): boolean {
  const cell = box.querySelector(`.${roleClass(RoleValues.Cursor)}`) ?? box.querySelector(`.${CURSOR} .cell`);
  const [place, room] = [cell?.getBoundingClientRect(), box.getBoundingClientRect()];
  return place !== undefined && place.top >= room.top - 1 && place.bottom <= room.bottom + 1;
}

/** The first drawing's lines and the line its cursor is on; how far down the tab box is scrolled and could be, in
 * pixels; whether the cursor is in view; and each section's heading, with how many lines it is under the top of the tab
 * box and whether the cursor is on it. */
export function patternShown(): object {
  const glass = shownGlass();
  const box = glass?.querySelector<HTMLElement>('.tab-box');
  const drawing = box?.querySelector<HTMLElement>(DRAWING);
  if (!box || !drawing) {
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
  };
}
