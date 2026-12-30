// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
// A toggle switch, whose track and knob the style sheet draws. A click on it presses Toggle, which flips it; a click on
// the rest of its field only puts the cursor there.
import type { Command } from '../generated/descriptions';

const TOGGLE: Command = 'Toggle';

export function Toggle({ isOn }: { isOn: boolean }) {
  return <span class={isOn ? 'toggle on' : 'toggle'} data-action={TOGGLE} />;
}
