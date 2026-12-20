// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
// The legend at the foot of every page's glass: the page's own keys that act where its cursor is, each its keys
// inverted beside its title, a click on it giving its command as its keys do (2474, LOOP-1.2).
import type { UiLegendDescription } from '../generated/descriptions';

/** The legend stands at the glass's foot on every page, empty where no key of the page's own acts, so that what the
 * glass shows above it keeps its room as the cursor moves; its keys wrap onto further lines rather than be cut. */
export function Legend({ legend }: { legend: UiLegendDescription | null }) {
  return (
    <div class="page-legend">
      {legend?.keys.map((key) => (
        <span class="page-legend-key" data-action={key.command}>
          <span class="page-legend-keys">{key.keys}</span>
          <span class="page-legend-title">{key.title}</span>
        </span>
      ))}
    </div>
  );
}
