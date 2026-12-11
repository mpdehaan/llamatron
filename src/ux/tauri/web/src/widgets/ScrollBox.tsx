// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
// A fixed number of rows with a box drawn round them and plain text scroll arrows at its right, scrolling inside its
// own area and nowhere else: by the arrows, by the pointer's wheel, and to keep the cursor's row in view.
import type { ComponentChildren } from 'preact';
import type { TargetId } from '../generated/descriptions';
import { SCROLL_AREA, SCROLL_BOX, useCursorInView } from './scrolling';

/** The arrows, as text. */
const UP_ARROW = '▲';
const DOWN_ARROW = '▼';

export function ScrollBox({ rows, cursor, children }: { rows: number; cursor: TargetId | null; children: ComponentChildren }) {
  const area = useCursorInView(cursor);
  return (
    <div class={SCROLL_BOX} style={{ '--shown-rows': rows }}>
      <div class={SCROLL_AREA} ref={area}>
        {children}
      </div>
      <div class="scroll-arrows">
        <span class="scroll-arrow" data-scroll-rows={-1}>
          {UP_ARROW}
        </span>
        <span class="scroll-arrow" data-scroll-rows={1}>
          {DOWN_ARROW}
        </span>
      </div>
    </div>
  );
}
