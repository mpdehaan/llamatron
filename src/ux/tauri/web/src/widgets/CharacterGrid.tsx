// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
// A drawing as the terminal draws it, one fixed cell a character, its box characters lining up; it scrolls inside the
// glass where it is larger than the room it has.
import type { UiCharacterGrid as Grid } from '../generated/descriptions';
import { SCROLL_AREA } from './scrolling';

export function CharacterGrid({ grid }: { grid: Grid }) {
  return <pre class={`${SCROLL_AREA} character-grid`}>{grid.lines.join('\n')}</pre>;
}
