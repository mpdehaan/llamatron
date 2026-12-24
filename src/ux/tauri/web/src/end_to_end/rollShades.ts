// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
// What the tests read of how the page paints a piano roll: the colors over each cell of its chords' rows, whether the
// cursor is in one, and the rows an octave's line is under.
import type { Role } from '../generated/descriptions';
import { RoleValues } from '../generated/descriptions';
import { SHAPES_CLASS, cellDots, roleClass } from '../widgets/Drawing';
import { HALF } from '../widgets/sheet';

/** The roles of the boxes that are notes, whose cells show a note and not the row's shade. */
const NOTE_ROLES: Role[] = [RoleValues.Note, RoleValues.ChordNote, RoleValues.HollowNote, RoleValues.NoteBehind];
/** What a color has that paints nothing. */
const NO_PAINT = 'none';

/** The shapes of a kind and a role of a drawing that the page paints, in the order it paints them. */
function painted(drawing: Element, kind: string, role: Role | null): Element[] {
  const shapes = [...drawing.querySelectorAll(`.${SHAPES_CLASS} > ${kind}${role ? `.${roleClass(role)}` : ''}`)];
  return shapes.filter((shape) => getComputedStyle(shape).display !== NO_PAINT);
}

/** An attribute of a shape as a number of dots. */
const dots = (shape: Element, name: string) => Number(shape.getAttribute(name));

/** Whether a box covers a dot of its drawing. */
function covers(box: Element, x: number, y: number): boolean {
  const [left, top] = [dots(box, 'x'), dots(box, 'y')];
  return left <= x && x < left + dots(box, 'width') && top <= y && y < top + dots(box, 'height');
}

/** The colors painted over a dot of a drawing, the lowest first; none where a note is painted over it. */
function colorsAt(boxes: Element[], x: number, y: number): string | null {
  const over = boxes.filter((box) => covers(box, x, y));
  if (over.some((box) => NOTE_ROLES.some((role) => box.classList.contains(roleClass(role))))) {
    return null;
  }
  const fills = over.map((box) => getComputedStyle(box).fill);
  return fills.filter((fill) => fill !== NO_PAINT).join(' under ');
}

/** The colors in the middle of every cell without a note of the chords' rows, each once: one where every row of a chord
 * has one shade. None where the cursor, by whose cell the others are found, is not in the drawing. */
function chordShades(drawing: Element): string[] {
  const [cursor] = painted(drawing, 'rect', RoleValues.Cursor);
  if (!cursor) {
    return [];
  }
  const boxes = painted(drawing, 'rect', null);
  const [step, middle] = [dots(cursor, 'width'), dots(cursor, 'x') + dots(cursor, 'width') * HALF];
  const shades = painted(drawing, 'rect', RoleValues.ChordCell).flatMap((row) => {
    const [left, down] = [dots(row, 'x'), dots(row, 'y') + dots(row, 'height') * HALF];
    const count = Math.round(dots(row, 'width') / step);
    const first = middle + Math.ceil((left - middle) / step) * step;
    return Array.from({ length: count }, (_, at) => colorsAt(boxes, first + at * step, down));
  });
  return [...new Set(shades.filter((shade) => shade !== null))];
}

/** Whether the cursor's cell is one of a chord's row, with no note in it. */
function isCursorOnChord(drawing: Element): boolean {
  const [cursor] = painted(drawing, 'rect', RoleValues.Cursor);
  if (!cursor) {
    return false;
  }
  const middle = (start: string, length: string) => dots(cursor, start) + dots(cursor, length) * HALF;
  const [x, y] = [middle('x', 'width'), middle('y', 'height')];
  const isShaded = painted(drawing, 'rect', RoleValues.ChordCell).some((row) => covers(row, x, y));
  return isShaded && colorsAt(painted(drawing, 'rect', null), x, y) !== null;
}

/** The first word of the line over each octave's line, its row's note, where the octave's line is painted solid, as wide as
 * the grid, its rows' names included, and after every shade of a row. */
function octaveRows(drawing: HTMLElement): string[] {
  const frame = painted(drawing, 'line', RoleValues.GridFrame);
  const [left, right] = [
    Math.min(...frame.map((line) => dots(line, 'x1'))),
    Math.max(...frame.map((line) => dots(line, 'x2'))),
  ];
  const shades = [RoleValues.ChordCell, RoleValues.OutsideRow].flatMap((role) => painted(drawing, 'rect', role));
  const isWhole = (line: Element) => {
    const style = getComputedStyle(line);
    const isOver = shades.every((shade) => shade.compareDocumentPosition(line) & Node.DOCUMENT_POSITION_FOLLOWING);
    const isSolid = style.stroke !== NO_PAINT && style.strokeDasharray === NO_PAINT;
    return isOver && isSolid && dots(line, 'x1') === left && dots(line, 'x2') === right;
  };
  const lines = drawing.textContent.split('\n');
  const rows = painted(drawing, 'line', RoleValues.OctaveBoundary)
    .filter(isWhole)
    .map((line) => lines[Math.round(dots(line, 'y1') / cellDots().down) - 1]);
  return rows.map((row) => row?.trim().split(' ')[0] ?? '');
}

/** The colors of the chords' rows, whether the cursor is on a cell of one, and the rows an octave's line is under. */
export function rollShades(drawing: HTMLElement): object {
  return {
    chord_shades: chordShades(drawing),
    is_cursor_on_chord: isCursorOnChord(drawing),
    octave_rows: octaveRows(drawing),
  };
}
