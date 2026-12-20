// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
// The legend under every page, on a strip of glass of its own: the page's own keys that act where its cursor is, each
// its keys inverted beside its title, a click on it giving its command as its keys do (2474, LOOP-1.2).
import type { UiLegendDescription } from '../generated/descriptions';

/** The strip stands under every page, empty where no key of the page's own acts, so that the page's glass keeps its
 * height as the cursor moves (a page keeps its height in every state). */
export function Legend({ legend }: { legend: UiLegendDescription | null }) {
  return (
    <div class="page-legend-strip">
      <div class="page-legend">
        {legend?.keys.map((key) => (
          <span class="page-legend-key" data-action={key.command}>
            <span class="page-legend-keys">{key.keys}</span>
            <span class="page-legend-title" title={key.title}>
              {key.title}
            </span>
          </span>
        ))}
      </div>
    </div>
  );
}
