// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
// A status light: the lights' loop gives it its state each frame, and the style sheet paints each state, the muted
// one as the ban icon in place of the light.
import type { UiLightId } from '../generated/descriptions';
import { ICONS, Icon } from '../icons';

export function Light({ light }: { light: UiLightId }) {
  return (
    <span class="light" data-light={light}>
      <Icon icon={ICONS.muted} />
    </span>
  );
}
