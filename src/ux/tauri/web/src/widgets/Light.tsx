// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
// A status light: the lights' loop gives it its state each frame, and the style sheet paints each state.
import type { LightId } from '../generated/descriptions';

export function Light({ light }: { light: LightId }) {
  return <span class="light" data-light={light} />;
}
