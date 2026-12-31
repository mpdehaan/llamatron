// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
// A drawing, one fixed cell a character, its box characters lining up; it scrolls inside the glass where it is larger
// than the room it has. Each run of its text takes the class of the role it plays, which the style sheet gives its look:
// a cell that can hold no value filled, a value given from elsewhere in the unlit ink, dim text in
// the ink at half strength; and while the page's cursor is in it, the drawing is the cursor's one place and the cells
// its own cursor covers are lit and outlined. Its lines take the height of their kind: a line of text,
// or a taller row notes stand on as bars. A value the drawing names a cell for, such as a grid
// step's, is centered across its cell's whole width, finer than a character. Its lines, boxes and paths, such as the piano roll's
// notes and its cursor's outline, are a layer of shapes under the text, placed in dots, cell for cell.
import { memo } from 'preact/compat';

import { CHARACTER_GRID, CURSOR } from '../classNames';
import type {
  CellSpan,
  Dot,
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
import { CornerSigns, NoteBar, type CornerShown } from './NoteBar';
import { NOTE_HATCH, NoteFills } from './NoteFills';
import { OVERVIEW_PLAY_HEAD, STEPS_PLAY_HEAD } from './PlayHead';
import { DrawnName, TrackNotes, type NameShown } from './SceneShapes';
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

/** A primitive drawn in the layer of shapes. */
type ShapeShown = Exclude<Primitive, CornerShown | NameShown>;

/** Whether a primitive is a sign at a note's corner, or a name, each of which is in a layer of its own. */
const isCorner = (primitive: Primitive): primitive is CornerShown => primitive.kind === PrimitiveKinds.Corner;
const isName = (primitive: Primitive): primitive is NameShown => primitive.kind === PrimitiveKinds.Name;
const isShape = (primitive: Primitive): primitive is ShapeShown => !isCorner(primitive) && !isName(primitive);

/** The role of a shape, a kind that has only one being that one. */
function roleOf(primitive: ShapeShown): Role {
  switch (primitive.kind) {
    case PrimitiveKinds.Handle:
      return RoleValues.DragHandle;
    case PrimitiveKinds.TrackNotes:
      return RoleValues.TrackNote;
    case PrimitiveKinds.ManyTracks:
      return RoleValues.ManyTracks;
    case PrimitiveKinds.Bar:
    case PrimitiveKinds.Box:
    case PrimitiveKinds.Curve:
    case PrimitiveKinds.Line:
    case PrimitiveKinds.Notes:
    case PrimitiveKinds.Path:
      return primitive.role;
  }
}

/** A dot as a path writes it. */
const written = (dot: Dot) => `${dot.x} ${dot.y}`;

/** A primitive as its shape, in dots, with its role's class; a drag handle as its area, which the style sheet hides; a
 * note of a pattern compared filled with lines at 45 degrees. */
function Shape({ primitive }: { primitive: ShapeShown }) {
  const kind = roleClass(roleOf(primitive));
  switch (primitive.kind) {
    case PrimitiveKinds.Bar:
      return <NoteBar bar={primitive} kind={kind} />;
    case PrimitiveKinds.Curve: {
      const { from, controls, to } = primitive;
      return <path class={kind} d={`M${written(from)}C${[...controls, to].map(written).join(' ')}`} />;
    }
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
    case PrimitiveKinds.TrackNotes:
    case PrimitiveKinds.ManyTracks:
      return <TrackNotes notes={primitive} kind={kind} />;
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

/** Whether a shape is a note filled with lines or with dots. */
const hasNoteFill = (primitive: ShapeShown) =>
  roleOf(primitive) === RoleValues.NoteBehind ||
  primitive.kind === PrimitiveKinds.ManyTracks ||
  (primitive.kind === PrimitiveKinds.Bar && primitive.look.is_dotted);

/** A shape drawn again only when its primitive changes. */
const ShownShape = memo(Shape);

/** Some primitives as the shapes of one layer; none for what is in a layer of its own. */
export function LayerShapes({ primitives }: { primitives: Primitive[] }) {
  const shapes = primitives.filter(isShape);
  return (
    <>
      {shapes.map((primitive) => (
        <ShownShape primitive={primitive} />
      ))}
    </>
  );
}

/** How many characters a drawing's longest line has. */
export const columnsOf = (drawing: DrawingShown) =>
  Math.max(0, ...drawing.lines.map((text) => Array.from(text).length));

/** The drawing's primitives laid under its text, cell for cell, in dots, as wide as its longest line and as tall as its
 * lines; where the line of the moment playing can stand down the drawing, its first and last dot down, which the tab
 * box's one play head reads. */
function Shapes({ drawing, isCursorIn }: { drawing: DrawingShown; isCursorIn: boolean }) {
  const corners = drawing.primitives.filter(isCorner);
  const names = drawing.primitives.filter(isName);
  const shapes = drawing.primitives.filter(isShape);
  const shown = shapes.filter((primitive) => isCursorIn || !CURSOR_ROLES.includes(roleOf(primitive)));
  const columns = columnsOf(drawing);
  const lines = drawing.lines.length;
  const dots = cellDots();
  const size = { across: columns * dots.across, down: lines * dots.down };
  const place = { '--columns': columns, '--lines': lines };
  const [steps, overview] = [drawing.play_head, drawing.overview_play_head];
  const playHeads = {
    [STEPS_PLAY_HEAD.top]: steps?.top,
    [STEPS_PLAY_HEAD.bottom]: steps?.bottom,
    [OVERVIEW_PLAY_HEAD.top]: overview?.top,
    [OVERVIEW_PLAY_HEAD.bottom]: overview?.bottom,
  };
  return (
    <>
      <svg
        class={SHAPES_CLASS}
        style={place}
        viewBox={`0 0 ${size.across} ${size.down}`}
        preserveAspectRatio="none"
        aria-hidden="true"
        {...playHeads}
      >
        {shown.some(hasNoteFill) && <NoteFills />}
        <LayerShapes primitives={shown} />
      </svg>
      {corners.length > 0 && (
        <CornerSigns corners={corners} size={size} place={place} kind={roleClass(RoleValues.CornerMark)} />
      )}
      {names.map((name) => (
        <DrawnName name={name} kind={roleClass(name.role)} />
      ))}
    </>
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
    <>
      {shown.caption !== undefined && <div class="drawing-caption">{shown.caption}</div>}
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
    </>
  );
}
