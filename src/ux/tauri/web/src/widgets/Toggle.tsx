// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
// A toggle drawn as the program's own marks are: an empty square when off, a square with a filled square inside when
// on. Painted, not typed, so it is the same on every glass whatever the font holds. A click on the square presses
// Toggle, which flips it; a click on the rest of its field only puts the cursor there.
import type { UiActionId } from '../generated/descriptions';

const TOGGLE: UiActionId = 'Toggle';

export function Toggle({ isOn }: { isOn: boolean }) {
  return <span class={isOn ? 'toggle on' : 'toggle'} data-action={TOGGLE} />;
}
