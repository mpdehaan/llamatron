// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
// A chevron at one end of a row of whole items, a row of tabs or of columns, in the glass's margin beside it, shown only
// while the row has more past that end, a click on it moving the row by one item (scrolling.ts's scrollByChevron).
import { ICONS, Icon } from '../icons';

/** An end of a row: its chevron's class and icon are its name, and its step the way a click moves. */
export const CHEVRON_STEPS = { before: -1, after: 1 } as const;
export type ChevronEnd = keyof typeof CHEVRON_STEPS;

export function Chevron({ end }: { end: ChevronEnd }) {
  return (
    <span class={`chevron ${end}`} data-scroll-run={CHEVRON_STEPS[end]}>
      <Icon icon={ICONS[end]} />
    </span>
  );
}
