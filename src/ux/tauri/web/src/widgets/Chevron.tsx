// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
// A chevron at one end of a row of whole items or of an area that scrolls across, shown only while it holds more past
// that end, a click on it showing what lies past (scrolling.ts's scrollByChevron).
import { ICONS, Icon } from '../icons';

/** An end of a row or an area: its chevron's class and icon are its name, and its step the way a click moves. */
export const CHEVRON_STEPS = { before: -1, after: 1 } as const;
export type ChevronEnd = keyof typeof CHEVRON_STEPS;

export function Chevron({ end }: { end: ChevronEnd }) {
  return (
    <span class={`chevron ${end}`} data-scroll-run={CHEVRON_STEPS[end]}>
      <Icon icon={ICONS[end]} />
    </span>
  );
}
