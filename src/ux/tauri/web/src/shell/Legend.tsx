// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
// The legend at the foot of the page: the keys of the page, or of the window or dialog open over it, that act where its
// cursor is, each its keys in reverse video beside its title, a click on it giving its command as its keys do (2474,
// LOOP-1.2). While it is hidden it takes no room.
import { LEGEND_KEY } from '../classNames';
import type { UiLegendDescription, UiLegendKey } from '../generated/descriptions';
import { characters } from '../widgets/characters';

/** The class of the legend. */
export const LEGEND_LINE = 'page-legend';
/** The class of the room a legend takes. */
export const LEGEND_ROOM = 'page-legend-room';
/** A character of a legend's room, one cell wide as each character of a legend is. */
const ROOM_CHARACTER = '0';
/** The cells a key takes beside its characters: half of one on each side of its keys, and one before its title. */
const CELLS_AROUND_KEYS = 2;

/** The keys of a legend as one word a key, as wide as the key, so that the words wrap where the keys do. */
function roomText(keys: UiLegendKey[]): string {
  const cells = ({ keys, title }: UiLegendKey) => characters(keys + title).length + CELLS_AROUND_KEYS;
  return keys.map((key) => ROOM_CHARACTER.repeat(cells(key))).join(' ');
}

/** The room of each of some legends, one over the other, each as one text not seen. */
function Rooms({ legends }: { legends: UiLegendKey[][] }) {
  return (
    <>
      {legends.map((keys, place) => (
        <div class={LEGEND_ROOM} aria-hidden={true} key={place}>
          {roomText(keys)}
        </div>
      ))}
    </>
  );
}

/** The room that the legend takes at the page's foot, under the dialog open over the page: that of every place of the
 * page, and that of the dialog's keys, which the legend lists. */
export function LegendUnderDialog({ legend }: { legend: UiLegendDescription | null }) {
  return (
    legend?.is_shown && (
      <div class="legend-under-dialog">
        <div class={LEGEND_LINE}>
          <Rooms legends={[...legend.rooms, legend.keys]} />
        </div>
      </div>
    )
  );
}

/** The legend at the glass's foot, its keys one after another, wrapped onto further lines rather than be cut; as tall as
 * the longest that any place of the page can have in the glass's width, so that what the glass shows above it stays
 * where it is as the cursor moves, and the room follows the window's size. */
export function Legend({ legend }: { legend: UiLegendDescription | null }) {
  if (!legend?.is_shown) {
    return null;
  }
  return (
    <div class={LEGEND_LINE}>
      <Rooms legends={legend.rooms} />
      <div class="page-legend-line" key="shown">
        {legend.keys.map((key) => (
          <span class={LEGEND_KEY} data-action={key.command} key={key.command}>
            <span class="page-legend-keys">{key.keys}</span>
            <span class="page-legend-title">{key.title}</span>
          </span>
        ))}
      </div>
    </div>
  );
}
