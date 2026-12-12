// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
// The key legend at the foot of the glass, as the tracker's at the foot of its pages: each key that acts where the
// person is, beside its action's title, in the order Rust gives them, under a rule; its room is the same on every
// page, so that nothing above it moves as its keys change.
import type { KeyLegend } from '../generated/descriptions';

export function Legend({ legend }: { legend: KeyLegend | null }) {
  return (
    <div class="legend">
      {legend?.keys.map((key) => (
        <span class="legend-key">
          <span class="legend-keys">{key.keys}</span>
          <span class="legend-title">{key.title}</span>
        </span>
      ))}
    </div>
  );
}
