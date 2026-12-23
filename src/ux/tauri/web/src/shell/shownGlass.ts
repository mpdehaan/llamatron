// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
// The glass a person sees, of those one over another while a page is open over Arrange or slides away, and the places
// drawn there.
import { LEAVING } from '../classNames';
import type { UiTargetId } from '../generated/descriptions';

/** The glass the person sees: the one on top, never one sliding away. */
export function shownGlass(): HTMLElement | null {
  const glasses = document.querySelectorAll<HTMLElement>(`.glass:not(.${LEAVING})`);
  return glasses[glasses.length - 1] ?? null;
}

/** The elements a target names, the outermost first, such as a track's header and the upper half of it: those of the
 * glass shown, a page under it having the same targets for places of its own; else those of the rest of the window. */
export function placesOf(target: UiTargetId | null): HTMLElement[] {
  const named = `[data-target="${target}"]`;
  const onGlass = shownGlass()?.querySelectorAll<HTMLElement>(named) ?? [];
  return [...(onGlass.length > 0 ? onGlass : document.querySelectorAll<HTMLElement>(named))];
}
