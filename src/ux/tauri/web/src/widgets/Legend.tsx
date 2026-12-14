// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
// The key legend at the foot of the glass, as the tracker's at the foot of its pages: each of the page's own keys
// where the person is, beside its action's title, in the order Rust gives them, under a rule, in cells lined up in
// columns over the lines its description gives; keys past the last line are left to the keys list. Its room is the
// same on every page, so that nothing above it moves as its keys change; hidden, it has no lines and no room.
import type { UiKeyLegend } from '../generated/descriptions';

export function Legend({ legend }: { legend: UiKeyLegend | null }) {
  if (legend?.lines === 0) return null;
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
