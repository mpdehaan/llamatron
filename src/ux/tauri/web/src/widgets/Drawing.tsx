// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
// A drawing, one fixed cell a character, its box characters lining up; it scrolls inside the glass where it is larger
// than the room it has. Each run of its text takes the class of the role it plays, which the style sheet gives its look:
// the step playing lit, a cell that can hold no value filled, a value given from elsewhere in the unlit ink, dim text in
// the ink at half strength; and while the page's cursor is in it, the drawing is the cursor's one place and the cells
// its own cursor covers are inverted, as the tracker draws them. A value the drawing names a cell for, such as a grid
// step's, is centered across its cell's whole width, finer than a character. Its lines, boxes and paths, such as the piano roll's
// notes and its cursor's outline, are a layer of shapes under the text, placed in dots, cell for cell.
import type { ComponentChildren } from 'preact';
import type {
  CellSpan,
  Drawing as DrawingShown,
  Primitive,
  Role,
  RoleRun,
  UiDrawing,
  UiTargetId,
} from '../generated/descriptions';
import { PrimitiveKinds, RoleValues } from '../generated/descriptions';
import { SCROLL_AREA } from './scrolling';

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
/** The class of the layer of shapes laid under a drawing's text, and of its play head's own layer; the style sheet's
 * token of the dot across the play head's layer is slid to. */
export const SHAPES_CLASS = 'drawing-shapes';
export const PLAY_HEAD_LAYER_CLASS = 'play-head-layer';
export const PLAY_HEAD_DOT_TOKEN = '--play-head-dot';

/** A measure of the page's from its style sheet. */
const tokenOf = (name: string) => Number(getComputedStyle(document.documentElement).getPropertyValue(name));

/** The dots a character cell holds across and down. */
export const cellDots = () => ({ across: tokenOf(DOTS_ACROSS_TOKEN), down: tokenOf(DOTS_DOWN_TOKEN) });

/** The roles drawn only while the page's cursor is in the drawing. */
const CURSOR_ROLES: Role[] = [RoleValues.Cursor];

/** The class of a drawing the pointer stands over a drag handle's area in, which the style sheet gives the
 * left-and-right resize pointer. */
export const OVER_HANDLE_CLASS = 'over-handle';

/** The role of a primitive, a drag handle's being its own. */
const roleOf = (primitive: Primitive): Role =>
  primitive.kind === PrimitiveKinds.Handle ? RoleValues.DragHandle : primitive.role;

/** A primitive as its shape, in dots, with its role's class; a drag handle as its bar, carrying its area. */
function Shape({ primitive }: { primitive: Primitive }) {
  const kind = roleClass(roleOf(primitive));
  switch (primitive.kind) {
    case PrimitiveKinds.Handle: {
      const { area, bar } = primitive;
      return (
        <rect
          class={kind}
          x={bar.left}
          y={bar.top}
          width={bar.width}
          height={bar.height}
          data-area-left={area.left}
          data-area-top={area.top}
          data-area-width={area.width}
          data-area-height={area.height}
        />
      );
    }
    case PrimitiveKinds.Box: {
      const { left, top, width, height } = primitive.area;
      return <rect class={kind} x={left} y={top} width={width} height={height} />;
    }
    case PrimitiveKinds.Line:
      return <line class={kind} x1={primitive.from.x} y1={primitive.from.y} x2={primitive.to.x} y2={primitive.to.y} />;
    case PrimitiveKinds.Path:
      return <polyline class={kind} points={primitive.points.map((dot) => `${dot.x},${dot.y}`).join(' ')} />;
  }
}

/** A layer of shapes over the drawing's cells, in dots, `columns` characters wide (a part of one where narrower) and as
 * tall as the drawing's lines. */
function Layer({
  drawing,
  columns,
  kind,
  children,
}: {
  drawing: DrawingShown;
  columns: number;
  kind: string;
  children: ComponentChildren;
}) {
  const lines = drawing.lines.length;
  return (
    <svg
      class={kind}
      style={{ '--columns': columns, '--lines': lines }}
      viewBox={`0 0 ${columns * cellDots().across} ${lines * cellDots().down}`}
      preserveAspectRatio="none"
      aria-hidden="true"
    >
      {children}
    </svg>
  );
}

/** The drawing's primitives laid under its text, cell for cell, in dots; and the line of the moment playing where the
 * drawing has one, in a layer of its own one dot wide at the drawing's left edge, which the lights show and slide to
 * the dot playing each frame: WebKit draws a filter such as the line's glow on a layer and never on a shape inside
 * one, and a layer only slid is moved by the screen's compositor without being drawn and filtered again. */
function Shapes({ drawing, isCursorIn }: { drawing: DrawingShown; isCursorIn: boolean }) {
  const shown = drawing.primitives.filter((primitive) => isCursorIn || !CURSOR_ROLES.includes(roleOf(primitive)));
  const columns = Math.max(0, ...drawing.lines.map((text) => Array.from(text).length));
  const span = drawing.play_head;
  return (
    <>
      <Layer drawing={drawing} columns={columns} kind={SHAPES_CLASS}>
        {shown.map((primitive) => (
          <Shape primitive={primitive} />
        ))}
      </Layer>
      {span && (
        <Layer drawing={drawing} columns={1 / cellDots().across} kind={`${SHAPES_CLASS} ${PLAY_HEAD_LAYER_CLASS}`}>
          <line class={roleClass(RoleValues.PlayHead)} x1={0} x2={0} y1={span.top} y2={span.bottom} />
        </Layer>
      )}
    </>
  );
}

export function Drawing({ shown, cursor }: { shown: UiDrawing; cursor: UiTargetId | null }) {
  const { lines, runs, centered, primitives, play_head } = shown.drawing;
  const isCursorIn = shown.target !== null && shown.target === cursor;
  const runsOn = (line: number) =>
    runs.filter((run) => run.line === line && (run.role !== RoleValues.Cursor || isCursorIn));
  const centeredOn = (line: number) => centered.filter((cell) => cell.line === line);
  return (
    <pre class={`${SCROLL_AREA} character-grid${isCursorIn ? ' cursor' : ''}`} data-target={shown.target ?? undefined}>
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
