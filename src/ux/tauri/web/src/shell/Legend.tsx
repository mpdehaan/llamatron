// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
// The legend at the foot of every page's glass: the page's own keys that act where its cursor is, each its keys
// inverted beside its title, a click on it giving its command as its keys do (2474, LOOP-1.2).
import type { UiLegendDescription, UiLegendKey } from '../generated/descriptions';

/** The keys of a legend one after another, wrapped onto further lines rather than be cut, each giving its command to
 * a click where the legend is the one shown. */
function Keys({ keys, isShown }: { keys: UiLegendKey[]; isShown: boolean }) {
  return (
    <div class={isShown ? 'page-legend-line' : 'page-legend-line room'} aria-hidden={!isShown}>
      {keys.map((key) => (
        <span class="page-legend-key" data-action={isShown ? key.command : undefined} key={key.command}>
          <span class="page-legend-keys">{key.keys}</span>
          <span class="page-legend-title">{key.title}</span>
        </span>
      ))}
    </div>
  );
}

/** The legend at the glass's foot on every page, as tall as the longest that any place of the page can have in the
 * glass's width, each of them laid out under it and not seen, so that what the glass shows above it stays where it is
 * as the cursor moves, and the room is worked out again as the window's size changes. */
export function Legend({ legend }: { legend: UiLegendDescription | null }) {
  return (
    <div class="page-legend">
      {legend?.rooms.map((keys, place) => (
        <Keys keys={keys} isShown={false} key={place} />
      ))}
      <Keys keys={legend?.keys ?? []} isShown={true} key="shown" />
    </div>
  );
}
