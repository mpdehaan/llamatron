// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
// A drawing, one fixed cell a character, its box characters lining up; it scrolls inside the glass where it is larger
// than the room it has. Each run of its text takes the class of the role it plays, which the style sheet gives its look:
// a cell that can hold no value filled, a value given from elsewhere in the unlit ink, dim text in
// the ink at half strength; and while the page's cursor is in it, the drawing is the cursor's one place and the cells
// its own cursor covers are inverted, as the tracker draws them. Its lines take the height of their kind: a line of text,
// or a taller row notes stand on as bars. A value the drawing names a cell for, such as a grid
// step's, is centered across its cell's whole width, finer than a character. Its lines, boxes and paths, such as the piano roll's
// notes and its cursor's outline, are a layer of shapes under the text, placed in dots, cell for cell.
import { memo } from 'preact/compat';

import { CHARACTER_GRID, CURSOR } from '../classNames';
import type {
  CellSpan,
  Drawing as DrawingShown,
  LineKind,
  Primitive,
  Role,
  RoleRun,
  UiDrawing,
  UiTargetId,
} from '../generated/descriptions';
import { PrimitiveKinds, RoleValues } from '../generated/descriptions';
import { pictureView, shapeOf } from './ClipPicture';
import { NOTE_HATCH, NoteHatch } from './NoteHatch';
import { OVERVIEW_PLAY_HEAD, STEPS_PLAY_HEAD } from './PlayHead';
import { SCROLL_AREA } from './scrolling';
import { tokenOf } from './tokens';

/** A role's class, made from its name, so that a new role needs only its look in the style sheet. */
const ROLE_CLASS_PREFIX = 'role-';
export const roleClass = (role: Role) => `${ROLE_CLASS_PREFIX}${role}`;

/** The class of a cell whose value the style sheet centers across the cell's whole width, finer than a character. */
export const CENTERED_CELL_CLASS = 'centered-cell';
/** The style sheet's token of a centered cell's width, in characters. */
export const CELL_WIDTH_TOKEN = '--cell-width';

/** The characters from `start` to before `end`, each run of cells of one class drawn as one part. */
function classParts(characters: string[], classes: (string | null)[], start: number, end: number) {
  const parts = [];
  let from = start;
  for (let at = start + 1; at <= end; at++) {
    if (at < end && classes[at] === classes[from]) {
      continue;
    }
    const part = characters.slice(from, at).join('');
    const kind = classes[from];
    parts.push(kind === null ? part : <span class={kind}>{part}</span>);
    from = at;
  }
  return parts;
}

/** A line of the drawing, each cell drawn with the class of the run over it, the drawing's own cursor over any other,
 * such as dim text it covers; each run of cells of one class drawn as one part; and each cell a value is centered
 * across that holds a value drawn as one part as wide as the cell, the value centered in it with the class of the
 * cell's first character. */
function Line({ text, runs, centered }: { text: string; runs: RoleRun[]; centered: CellSpan[] }) {
  const characters = Array.from(text);
  const classes: (string | null)[] = characters.map(() => null);
  const isCursor = (run: RoleRun) => Number(run.role === RoleValues.Cursor);
  const cursorLast = [...runs].sort((a, b) => isCursor(a) - isCursor(b));
  for (const run of cursorLast) {
    classes.fill(roleClass(run.role), run.column, Math.min(run.column + run.width, characters.length));
  }
  const parts = [];
  let start = 0;
  for (const cell of centered) {
    const value = characters
      .slice(cell.column, cell.column + cell.width)
      .join('')
      .trim();
    if (!value || cell.column < start) {
      continue;
    }
    parts.push(...classParts(characters, classes, start, Math.min(cell.column, characters.length)));
    const kind = [CENTERED_CELL_CLASS, classes[cell.column]].filter(Boolean).join(' ');
    parts.push(
      <span class={kind} style={{ [CELL_WIDTH_TOKEN]: cell.width }}>
        {value}
      </span>,
    );
    start = cell.column + cell.width;
  }
  parts.push(...classParts(characters, classes, Math.min(start, characters.length), characters.length));
  return <>{parts}</>;
}

/** The style sheet's tokens of the dots a character cell holds across and down, written from the Rust. */
const DOTS_ACROSS_TOKEN = '--dots-across';
const DOTS_DOWN_TOKEN = '--dots-down';
/** The class of the layer of shapes laid under a drawing's text. */
export const SHAPES_CLASS = 'drawing-shapes';

/** The dots a character cell holds across and down. */
export const cellDots = () => ({ across: tokenOf(DOTS_ACROSS_TOKEN), down: tokenOf(DOTS_DOWN_TOKEN) });

/** The roles drawn only while the page's cursor is in the drawing. */
const CURSOR_ROLES: Role[] = [RoleValues.Cursor, RoleValues.CursorGap, RoleValues.CursorLabel];

/** The class of a drawing the pointer stands over a drag handle's area in, which the style sheet gives the
 * left-and-right resize pointer. */
export const OVER_HANDLE_CLASS = 'over-handle';

/** The class of the thin line down the middle of each line, right after it, which the style sheet draws only where
 * the line's role has a core, so that a bar line is two thin lines. */
const LINE_CORE_CLASS = 'line-core';

/** The role of a primitive, a drag handle's being its own. */
const roleOf = (primitive: Primitive): Role =>
  primitive.kind === PrimitiveKinds.Handle ? RoleValues.DragHandle : primitive.role;

/** A primitive as its shape, in dots, with its role's class; a drag handle as its area, which the style sheet hides; a
 * note of a pattern compared filled with lines at 45 degrees. */
function Shape({ primitive }: { primitive: Primitive }) {
  const kind = roleClass(roleOf(primitive));
  switch (primitive.kind) {
    case PrimitiveKinds.Handle:
    case PrimitiveKinds.Box: {
      const { left, top, width, height } = primitive.area;
      const style = roleOf(primitive) === RoleValues.NoteBehind ? { fill: NOTE_HATCH } : undefined;
      return <rect class={kind} style={style} x={left} y={top} width={width} height={height} />;
    }
    case PrimitiveKinds.Notes: {
      const { left, top, width, height } = primitive.area;
      const place = { x: left, y: top, width, height };
      return (
        <svg {...place} viewBox={pictureView()} preserveAspectRatio="none">
          <path class={kind} d={shapeOf(primitive.boxes)} />
        </svg>
      );
    }
    case PrimitiveKinds.Line: {
      const ends = { x1: primitive.from.x, y1: primitive.from.y, x2: primitive.to.x, y2: primitive.to.y };
      return (
        <>
          <line class={kind} {...ends} />
          <line class={LINE_CORE_CLASS} {...ends} />
        </>
      );
    }
    case PrimitiveKinds.Path:
      return <polyline class={kind} points={primitive.points.map((dot) => `${dot.x},${dot.y}`).join(' ')} />;
  }
}

/** A shape drawn again only when its primitive changes. */
const ShownShape = memo(Shape);

/** The drawing's primitives laid under its text, cell for cell, in dots, as wide as its longest line and as tall as its
 * lines; where the line of the moment playing can stand down the drawing, its first and last dot down, which the tab
 * box's one play head reads. */
function Shapes({ drawing, isCursorIn }: { drawing: DrawingShown; isCursorIn: boolean }) {
  const shown = drawing.primitives.filter((primitive) => isCursorIn || !CURSOR_ROLES.includes(roleOf(primitive)));
  const columns = Math.max(0, ...drawing.lines.map((text) => Array.from(text).length));
  const lines = drawing.lines.length;
  const dots = cellDots();
  const hasNotesBehind = shown.some((primitive) => roleOf(primitive) === RoleValues.NoteBehind);
  const [steps, overview] = [drawing.play_head, drawing.overview_play_head];
  const playHeads = {
    [STEPS_PLAY_HEAD.top]: steps?.top,
    [STEPS_PLAY_HEAD.bottom]: steps?.bottom,
    [OVERVIEW_PLAY_HEAD.top]: overview?.top,
    [OVERVIEW_PLAY_HEAD.bottom]: overview?.bottom,
  };
  return (
    <svg
      class={SHAPES_CLASS}
      style={{ '--columns': columns, '--lines': lines }}
      viewBox={`0 0 ${columns * dots.across} ${lines * dots.down}`}
      preserveAspectRatio="none"
      aria-hidden="true"
      {...playHeads}
    >
      {hasNotesBehind && <NoteHatch />}
      {shown.map((primitive) => (
        <ShownShape primitive={primitive} />
      ))}
    </svg>
  );
}

/** A kind of a drawing's lines as its class, made from its name, which the style sheet gives its lines' height. */
const LINES_CLASS_PREFIX = 'lines-';
export const linesClass = (kind: LineKind) => `${LINES_CLASS_PREFIX}${kind}`;

export function Drawing({ shown, cursor }: { shown: UiDrawing; cursor: UiTargetId | null }) {
  const { lines, line_kind, runs, centered, primitives, play_head } = shown.drawing;
  const isCursorIn = shown.target !== null && shown.target === cursor;
  const runsOn = (line: number) =>
    runs.filter((run) => run.line === line && (run.role !== RoleValues.Cursor || isCursorIn));
  const centeredOn = (line: number) => centered.filter((cell) => cell.line === line);
  const kind = `${SCROLL_AREA} ${CHARACTER_GRID} ${linesClass(line_kind)}${isCursorIn ? ` ${CURSOR}` : ''}`;
  return (
    <pre class={kind} data-target={shown.target ?? undefined}>
      {lines.map((text, line) => (
        <>
          {line > 0 && '\n'}
          <Line text={text} runs={runsOn(line)} centered={centeredOn(line)} />
        </>
      ))}
      {/* A last line left blank still takes its line, which a box of preformatted text would drop. */}
      {lines.length > 1 && lines[lines.length - 1] === '' && '\n'}
      {(primitives.length > 0 || play_head !== null) && <Shapes drawing={shown.drawing} isCursorIn={isCursorIn} />}
    </pre>
  );
}
