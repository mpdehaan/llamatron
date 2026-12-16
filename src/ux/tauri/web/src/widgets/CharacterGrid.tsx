// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
// A drawing as the terminal draws it, one fixed cell a character, its box characters lining up; it scrolls inside the
// glass where it is larger than the room it has. Its lit cells, such as the number of the step playing, are lit; a
// cell that can hold no value there is filled in the glass's unlit ink, so that it reads as unavailable at a glance; a
// cell showing a value its track or song gives is written in that ink; and
// while the page's cursor is in it, the drawing is the cursor's one place and the cells its own cursor covers are
// inverted, as the tracker draws them.
import type { UiCharacterGrid as Grid, UiGridMark, UiGridSpan, UiTargetId } from '../generated/descriptions';
import { SCROLL_AREA } from './scrolling';

/** Each mark's class: the step playing lit, a cell that can hold no value filled, a value given from elsewhere in the
 * unlit ink, the drawing's own cursor inverted. */
const MARK_CLASSES: Record<UiGridMark, string> = {
  Lit: 'lit',
  Blocked: 'blocked',
  Inherited: 'inherited',
  Cursor: 'cursor-cell',
};

/** A line of the drawing, its cells of each kind of span drawn with the span's class. */
function Line({ text, spans }: { text: string; spans: [UiGridSpan, string][] }) {
  const characters = Array.from(text);
  const parts = [];
  let at = 0;
  for (const [span, kind] of [...spans].sort(([a], [b]) => a.column - b.column)) {
    parts.push(characters.slice(at, span.column).join(''));
    parts.push(<span class={kind}>{characters.slice(span.column, span.column + span.width).join('')}</span>);
    at = span.column + span.width;
  }
  parts.push(characters.slice(at).join(''));
  return <>{parts}</>;
}

export function CharacterGrid({ grid, cursor }: { grid: Grid; cursor: UiTargetId | null }) {
  const isCursorIn = grid.target !== null && grid.target === cursor;
  const spans = (line: number): [UiGridSpan, string][] =>
    grid.marks
      .filter((span) => span.line === line && (span.mark !== 'Cursor' || isCursorIn))
      .map((span) => [span, MARK_CLASSES[span.mark]]);
  return (
    <pre
      class={`${SCROLL_AREA} character-grid${isCursorIn ? ' cursor' : ''}`}
      data-target={grid.target ?? undefined}
    >
      {grid.lines.map((text, line) => (
        <>
          {line > 0 && '\n'}
          <Line text={text} spans={spans(line)} />
        </>
      ))}
      {/* A last line left blank still takes its line, which a box of preformatted text would drop. */}
      {grid.lines.length > 1 && grid.lines[grid.lines.length - 1] === '' && '\n'}
    </pre>
  );
}
