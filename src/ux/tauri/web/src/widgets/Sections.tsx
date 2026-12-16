// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
// A page's sections that open and close, as a pattern's steps': each its heading's line as the terminal draws it, the
// box's sides at either end and its title marked open or closed as the tracker marks it, the cursor's title inverted;
// and under an open one its lines as the terminal draws them.
import type { UiPageSection, UiTargetId } from '../generated/descriptions';
import { CharacterGrid } from './CharacterGrid';

/** The tracker's marks of an open and a closed section. */
const OPEN_MARK = '-';
const CLOSED_MARK = '+';

/** A section's heading's line, its marked title a cell of its own between the line's two ends. */
function Heading({ section }: { section: UiPageSection }) {
  const title = `${section.is_open ? OPEN_MARK : CLOSED_MARK} ${section.title}`;
  const at = section.line.indexOf(title);
  if (at < 0) {
    return <span class="cell">{section.line}</span>;
  }
  return (
    <>
      {section.line.slice(0, at)}
      <span class="cell">{title}</span>
      {section.line.slice(at + title.length)}
    </>
  );
}

export function Sections({ sections, cursor }: { sections: UiPageSection[]; cursor: UiTargetId | null }) {
  return (
    <div class="sections">
      {sections.map((section) => (
        <>
          <div
            class={section.target === cursor ? 'section-heading cursor' : 'section-heading'}
            data-target={section.target}
          >
            <Heading section={section} />
          </div>
          {section.is_open && <CharacterGrid grid={section.grid} cursor={cursor} />}
        </>
      ))}
    </div>
  );
}
