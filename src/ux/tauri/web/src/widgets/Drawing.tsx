// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
// A drawing, one fixed cell a character, its box characters lining up; it scrolls inside the glass where it is larger
// than the room it has. Each run of its text takes the class of the role it plays, which the style sheet gives its look:
// the step playing lit, a cell that can hold no value filled, a value given from elsewhere in the unlit ink, dim text in
// the ink at half strength; and while the page's cursor is in it, the drawing is the cursor's one place and the cells
// its own cursor covers are inverted, as the tracker draws them.
import type { Role, RoleRun, UiDrawing, UiTargetId } from '../generated/descriptions';
import { RoleValues } from '../generated/descriptions';
import { SCROLL_AREA } from './scrolling';

/** A role's class, made from its name, so that a new role needs only its look in the style sheet. */
const ROLE_CLASS_PREFIX = 'role-';
export const roleClass = (role: Role) => `${ROLE_CLASS_PREFIX}${role}`;

/** A line of the drawing, each cell drawn with the class of the run over it, the drawing's own cursor over any other,
 * such as dim text it covers; each run of cells of one class drawn as one part. */
function Line({ text, runs }: { text: string; runs: RoleRun[] }) {
  const characters = Array.from(text);
  const classes: (string | null)[] = characters.map(() => null);
  const isCursor = (run: RoleRun) => Number(run.role === RoleValues.Cursor);
  const cursorLast = [...runs].sort((a, b) => isCursor(a) - isCursor(b));
  for (const run of cursorLast) {
    classes.fill(roleClass(run.role), run.column, Math.min(run.column + run.width, characters.length));
  }
  const parts = [];
  let start = 0;
  for (let at = 1; at <= characters.length; at++) {
    if (at < characters.length && classes[at] === classes[start]) {
      continue;
    }
    const part = characters.slice(start, at).join('');
    const kind = classes[start];
    parts.push(kind === null ? part : <span class={kind}>{part}</span>);
    start = at;
  }
  return <>{parts}</>;
}

export function Drawing({ shown, cursor }: { shown: UiDrawing; cursor: UiTargetId | null }) {
  const { lines, runs } = shown.drawing;
  const isCursorIn = shown.target !== null && shown.target === cursor;
  const runsOn = (line: number) =>
    runs.filter((run) => run.line === line && (run.role !== RoleValues.Cursor || isCursorIn));
  return (
    <pre class={`${SCROLL_AREA} character-grid${isCursorIn ? ' cursor' : ''}`} data-target={shown.target ?? undefined}>
      {lines.map((text, line) => (
        <>
          {line > 0 && '\n'}
          <Line text={text} runs={runsOn(line)} />
        </>
      ))}
      {/* A last line left blank still takes its line, which a box of preformatted text would drop. */}
      {lines.length > 1 && lines[lines.length - 1] === '' && '\n'}
    </pre>
  );
}
