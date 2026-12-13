// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
// A gauge on the glass: a row of segments, those between its start and its value lit, its start at the center where
// the description says it fills from there. Dragged sideways with the pointer held: the drag is the page's one
// listener's, reported along the gauge's own box.
import type { UiTargetId } from '../generated/descriptions';

/** How many segments a gauge is drawn in: few enough for the eye to read. */
const SEGMENTS = 10;
const CENTER = 0.5;

export function Gauge({ target, fraction, isCentered }: { target: UiTargetId; fraction: number; isCentered: boolean }) {
  const start = isCentered ? Math.min(CENTER, fraction) : 0;
  const end = isCentered ? Math.max(CENTER, fraction) : fraction;
  const isLit = (segment: number) => {
    const middle = (segment + CENTER) / SEGMENTS;
    return middle >= start && middle <= end;
  };
  return (
    <span class="gauge" data-target={target}>
      {Array.from({ length: SEGMENTS }, (_, segment) => (
        <span class={isLit(segment) ? 'segment lit' : 'segment'} />
      ))}
    </span>
  );
}
