// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
// A page's sections that open and close, as the draws': each its row, marked open or closed as the tracker marks it,
// the cursor's row inverted with its mark, and under an open one its lines as the terminal draws them.
import type { UiPageSection, UiTargetId } from '../generated/descriptions';
import { CharacterGrid } from './CharacterGrid';

/** The tracker's marks of an open and a closed section. */
const OPEN_MARK = '-';
const CLOSED_MARK = '+';

export function Sections({ sections, cursor }: { sections: UiPageSection[]; cursor: UiTargetId | null }) {
  return (
    <div class="sections" style={{ '--table-columns': 'var(--cursor-mark-width) max-content' }}>
      {sections.map((section) => (
        <>
          <div class={section.target === cursor ? 'table-row cursor' : 'table-row'} data-target={section.target}>
            <span class="cursor-mark" />
            <span class="cell">{`${section.is_open ? OPEN_MARK : CLOSED_MARK} ${section.title}`}</span>
          </div>
          {section.is_open && <CharacterGrid grid={section.grid} />}
        </>
      ))}
    </div>
  );
}
