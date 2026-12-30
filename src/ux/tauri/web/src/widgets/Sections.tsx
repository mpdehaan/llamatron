// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
// A page's sections that open and close, as a pattern's steps': each its heading's line, its title with its mark open or
// closed, the cursor's title lit and outlined, the frame's sides at either end drawn by the style sheet; and under an open one
// its drawing.
import { CURSOR } from '../classNames';
import type { UiPageSection, UiTargetId } from '../generated/descriptions';
import { Drawing } from './Drawing';
import { MarkedText } from './MarkedText';
import { SECTION_HEADING_CLASS } from './PlayHead';

/** A section's heading's line, its title a cell of its own between the line's two ends. */
function SectionHeading({ section }: { section: UiPageSection }) {
  const { line, title, mark } = section;
  const at = line.indexOf(title);
  if (at < 0) {
    return <span class="cell">{line}</span>;
  }
  return (
    <>
      {line.slice(0, at)}
      <span class="cell">
        <MarkedText text={title} mark={mark} />
      </span>
      {line.slice(at + title.length)}
    </>
  );
}

export function Sections({ sections, cursor }: { sections: UiPageSection[]; cursor: UiTargetId | null }) {
  return (
    <div class="sections">
      {sections.map((section) => (
        <>
          <div
            class={section.target === cursor ? `${SECTION_HEADING_CLASS} ${CURSOR}` : SECTION_HEADING_CLASS}
            data-target={section.target}
          >
            <SectionHeading section={section} />
          </div>
          {section.is_open && <Drawing shown={section.grid} cursor={cursor} />}
        </>
      ))}
    </div>
  );
}
