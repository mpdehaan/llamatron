// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
// A fixed number of rows with a box drawn round them and plain text scroll arrows at its right, scrolling inside its
// own area and nowhere else: by the arrows, by the pointer's wheel, and to keep the cursor's row in view. The arrows
// run the area's full height and show only where it holds more rows than it shows; they are shared with a tab box
// taller than the glass (answer 1126). The sidebar's list shows a scroll mark in their place (LCD.8).
import type { ComponentChildren } from 'preact';
import type { UiTargetId } from '../generated/descriptions';
import {
  SCROLLED_BY_ARROWS,
  SCROLL_AREA,
  SCROLL_BLOCK,
  SCROLL_BOX,
  SCROLL_MARK,
  useCursorInView,
  useOverflowMark,
} from './scrolling';

/** The arrows, as text. */
const UP_ARROW = '▲';
const DOWN_ARROW = '▼';

/** The plain text arrows that scroll the area beside them by a row. */
export function ScrollArrows() {
  return (
    <div class="scroll-arrows">
      <span class="scroll-arrow" data-scroll-rows={-1}>
        {UP_ARROW}
      </span>
      <span class="scroll-arrow" data-scroll-rows={1}>
        {DOWN_ARROW}
      </span>
    </div>
  );
}

/** The thin track beside an area that scrolls, with the block on it showing where the area stands, which the area's
 * holder places (useOverflowMark). */
export function ScrollMark() {
  return (
    <div class={SCROLL_MARK}>
      <div class={SCROLL_BLOCK} />
    </div>
  );
}

export function ScrollBox({
  rows,
  cursor,
  children,
}: {
  rows: number;
  cursor: UiTargetId | null;
  children: ComponentChildren;
}) {
  const area = useCursorInView(cursor);
  const frame = useOverflowMark();
  return (
    <div class={`${SCROLL_BOX} ${SCROLLED_BY_ARROWS}`} style={{ '--shown-rows': rows }} ref={frame}>
      <div class={SCROLL_AREA} ref={area}>
        {children}
      </div>
      <ScrollArrows />
    </div>
  );
}
