// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
// A gauge on the glass: a row of segments, each lit as the description says. Dragged sideways with the pointer held:
// the drag is the page's one listener's, reported along the gauge's own box.
import type { UiTargetId } from '../generated/descriptions';

export function Gauge({ target, lit }: { target: UiTargetId; lit: boolean[] }) {
  return (
    <span class="gauge" data-target={target}>
      {lit.map((isLit) => (
        <span class={isLit ? 'segment lit' : 'segment'} />
      ))}
    </span>
  );
}
