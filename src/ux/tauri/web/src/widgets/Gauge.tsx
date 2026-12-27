// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
// A gauge on the glass: a row of segments drawn by the style sheet, those from one to another lit and a mark at zero
// where the description says. Dragged sideways with the pointer pressed: the drag is the page's one listener's, reported
// along the gauge's own box.
import { GAUGE } from '../classNames';
import type { UiGaugeTextCells, UiTargetId } from '../generated/descriptions';

/** A gauge's lit segments, from the first to the one after the last, and the segment its mark at zero is before. */
type UiGaugeShown = { target: UiTargetId; from: number; to: number; zero: number | null };

/** The room of the numbers and of the units beside the gauges of a box, as its style takes them. */
export function gaugeTextCells({ number, unit }: UiGaugeTextCells) {
  return { '--gauge-number-cells': number, '--gauge-unit-cells': unit };
}

export function Gauge({ target, from, to, zero }: UiGaugeShown) {
  return (
    <span class={GAUGE} data-target={target} style={{ '--lit-from': from, '--lit-to': to }}>
      {zero !== null && <span class="zero-mark" style={{ '--zero-at': zero }} />}
    </span>
  );
}
