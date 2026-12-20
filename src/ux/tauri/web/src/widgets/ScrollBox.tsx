// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
// The scroll mark beside every area that scrolls (3387 A), and a fixed number of rows with a box drawn round them,
// scrolling inside its own area and nowhere else: by the pointer's wheel, by dragging its mark's block, and to keep the
// cursor's row in view. The mark shows only where the area holds more than it shows.
import type { ComponentChildren } from 'preact';
import type { UiTargetId } from '../generated/descriptions';
import {
  ACROSS_MARK,
  SCROLL_AREA,
  SCROLL_BLOCK,
  SCROLL_BOX,
  SCROLL_FRAME,
  SCROLL_MARK,
  useCursorInView,
  useOverflowMark,
} from './scrolling';

/** The thin track beside an area that scrolls up and down, or under one that scrolls across, with the block on it
 * showing where the area stands, which the area's holder places (useOverflowMark). */
export function ScrollMark({ isAcross = false }: { isAcross?: boolean }) {
  return (
    <div class={isAcross ? `${SCROLL_MARK} ${ACROSS_MARK}` : SCROLL_MARK}>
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
    <div class={`${SCROLL_BOX} ${SCROLL_FRAME}`} style={{ '--shown-rows': rows }} ref={frame}>
      <div class={SCROLL_AREA} ref={area}>
        {children}
      </div>
      <ScrollMark />
    </div>
  );
}
