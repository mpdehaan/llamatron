// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
// The places of the glass a cursor can be on, each looked at where a person's pointer would press it, so that a place
// that is covered, cut off or too small to see is found; and the glass's drawing, pressed at one of its characters.
import { lastAnswer } from '../bridge';
import { CHARACTER_GRID, CURSOR } from '../classNames';
import { RoleValues } from '../generated/descriptions';
import { SECONDARY_BUTTON, targetElement } from '../input';
import { CELL_WIDTH_TOKEN, CENTERED_CELL_CLASS, SHAPES_CLASS, roleClass } from '../widgets/Drawing';
import { HALF } from '../widgets/sheet';
import { UNSEEN_TAB } from '../shell/Subwindow';
import { shownGlass } from '../shell/shownGlass';
import { FIELD_PLACE } from './layoutRules';
import { DRAWING, EDGE_GRAIN, characterMiddle, middle, painted, words } from './reading';
import { pointer } from './inputs';

/** The places of a page's glass a cursor can be on: a field, a list's row, a table's cell and a drawing. */
const PLACES = [FIELD_PLACE, '.table-row[data-target]', '.field-table .field-cell[data-target]', DRAWING].join(', ');

/** A press and a release at a point of the window, by the main button unless the second is asked, on whatever is shown
 * there; none where the point is outside it. */
function pressPoint([x, y]: [number, number], isSecond = false): Element | null {
  const press = isSecond ? { button: SECONDARY_BUTTON } : {};
  const at = document.elementFromPoint(x, y);
  if (at) {
    pointer('pointerdown', at, x, y, press);
    pointer('pointerup', at, x, y, press);
  }
  return at;
}

/** Each place of the glass scrolled into view: the problems found, by its words, where it is lower than a line of its own
 * text, or where the point in its middle is outside the glass or shows another thing, which would take the click. */
export function places(): string[] {
  const problems: string[] = [];
  const all = [...(shownGlass()?.querySelectorAll<HTMLElement>(PLACES) ?? [])];
  const isDrawn = (place: HTMLElement) => place.getClientRects().length > 0 && !place.closest(`.${UNSEEN_TAB}`);
  for (const place of all.filter(isDrawn)) {
    const name = words(place) ?? place.className;
    place.scrollIntoView({ block: 'nearest', inline: 'nearest' });
    const line = Number.parseFloat(getComputedStyle(place).lineHeight);
    const { height } = place.getBoundingClientRect();
    if (height < line - EDGE_GRAIN) {
      problems.push(`${name} is ${height} pixels high, less than its line of ${line}`);
    }
    const seen = targetElement(document.elementFromPoint(...middle(place)));
    if (seen === null || !place.contains(seen)) {
      const over = seen ? (words(seen) ?? seen.className) : 'nothing';
      problems.push(`the pointer in the middle of ${name} is on ${over}`);
    }
  }
  return problems;
}

/** The middle of the cursor of the glass's drawing, by the line and column of the character it is on; none where the
 * drawing shows no cursor. */
function cursorCharacter(drawing: HTMLElement): [number, number] | null {
  const cursor = drawing.querySelector(
    `.${SHAPES_CLASS} .${roleClass(RoleValues.Cursor)}, .${roleClass(RoleValues.Cursor)}`,
  );
  if (!cursor) {
    return null;
  }
  const [x, y] = middle(cursor);
  const [left, top] = characterMiddle(drawing, [0, 0]);
  const [right, bottom] = characterMiddle(drawing, [1, 1]);
  return [Math.floor((y - top) / (bottom - top) + HALF), Math.floor((x - left) / (right - left) + HALF)];
}

/** The glass's drawing that the cursor is in, or its first where the cursor is in none. */
function shownDrawing(): HTMLElement | null {
  const glass = shownGlass();
  const drawn = `.${CHARACTER_GRID}`;
  return glass?.querySelector<HTMLElement>(`${drawn}.${CURSOR}`) ?? glass?.querySelector<HTMLElement>(drawn) ?? null;
}

/** A drawing's lines of text, a character for each of its columns: a value centered across a cell has spaces around it
 * in place of the cell's other columns. */
function textLines(drawing: HTMLElement): string[] {
  const parts = [...drawing.childNodes].map((node) => {
    const text = node.textContent ?? '';
    if (!(node instanceof HTMLElement) || !node.classList.contains(CENTERED_CELL_CLASS)) {
      return text;
    }
    const width = Number(node.style.getPropertyValue(CELL_WIDTH_TOKEN));
    return text.padStart(Math.ceil((width + text.length) * HALF)).padEnd(width);
  });
  return parts.join('').split('\n');
}

/** The glass's drawing as it is shown: its text, a line each, how many solid bars it has, and where its cursor is. */
export function drawing(): object {
  const shown = shownDrawing();
  if (!shown) {
    return { error: 'the glass shows no drawing' };
  }
  const bars = shown.querySelectorAll(`.${SHAPES_CLASS} .${roleClass(RoleValues.Gauge)}`).length;
  return { lines: textLines(shown), bars, cursor: cursorCharacter(shown) };
}

/** A character of the glass's drawing scrolled into view and pressed, by the main button or the second: the drawing
 * then shown. */
export async function clickDrawing(at: [number, number], isSecond: boolean): Promise<object> {
  const shown = shownDrawing();
  if (!shown) {
    return { error: 'the glass shows no drawing' };
  }
  const pressed = pressPoint(characterMiddle(shown, at), isSecond);
  if (!pressed || !shown.contains(pressed)) {
    return { error: `the pointer at ${at.join(', ')} is not on the drawing` };
  }
  await lastAnswer;
  await painted();
  return drawing();
}
