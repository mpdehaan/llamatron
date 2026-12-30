// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
// The legend at the foot of the page, and the squares at the page's lower right corner, the last of which shows and
// hides it: the keys of the page, or of the window or dialog open over it, that act where its cursor is, each its keys in
// reverse video beside its title, a click on it giving its command as its keys do (2474, LOOP-1.2). While it is hidden
// it takes no room.
import { LEGEND_KEY, LEGEND_SQUARE } from '../classNames';
import {
  AvailabilityValues,
  type UiBarButton,
  type UiLegendDescription,
  type UiLegendKey,
} from '../generated/descriptions';
import { ICON_DRAWINGS, Icon } from '../icons';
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

/** The legend at the glass's foot, its keys one after another, wrapped onto further lines rather than be cut; as tall as
 * the longest that any place of the page can have in the glass's width, the room of each of them under it as one text
 * not seen, so that what the glass shows above it stays where it is as the cursor moves, and the room follows the
 * window's size. */
export function Legend({ legend }: { legend: UiLegendDescription | null }) {
  if (!legend?.is_shown) {
    return null;
  }
  return (
    <div class={LEGEND_LINE}>
      {legend.rooms.map((keys, place) => (
        <div class={LEGEND_ROOM} aria-hidden={true} key={place}>
          {roomText(keys)}
        </div>
      ))}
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

/** The squares, each with its icon or else its letter, at the same spot whether the legend is shown or not, a second
 * frame inside that of one that is on. */
export function LegendSquares({ squares }: { squares: UiBarButton[] }) {
  return (
    <nav class="legend-squares">
      {squares.map((square) => (
        <span
          class={square.availability === AvailabilityValues.Active ? `${LEGEND_SQUARE} lit` : LEGEND_SQUARE}
          data-action={square.action}
          title={square.hint}
          key={square.action}
        >
          {square.icon ? <Icon icon={ICON_DRAWINGS[square.icon]} /> : square.title}
        </span>
      ))}
    </nav>
  );
}
