// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
// The places of the glass a cursor can be on, each pressed where a person's pointer would press it: on whatever the
// page shows at that point, so that a place that is covered, cut off or too small to see is found.
import { lastAnswer } from '../bridge';
import { CHARACTER_GRID, CURSOR } from '../classNames';
import { RoleValues } from '../generated/descriptions';
import { SECONDARY_BUTTON, targetElement } from '../input';
import { SHAPES_CLASS, roleClass } from '../widgets/Drawing';
import { HALF } from '../widgets/pictureSide';
import { shownGlass } from '../shell/shownGlass';
import { FIELD_PLACE, legendInPlace } from './layoutRules';
import { DRAWING, EDGE_GRAIN, characterMiddle, middle, painted, subwindow, words } from './reading';
import { pointer, pressKey } from './inputs';

/** The places of a page's glass a cursor can be on: a field, a list's row, a table's cell and a drawing. */
const PLACES = [FIELD_PLACE, '.table-row[data-target]', '.field-table .field-cell[data-target]', DRAWING].join(', ');

/** What the words of a row that adds an item start with, whose click adds one. */
const ADDS = '+';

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

/** Whether the glass's cursor is on a place: on itself, in it, or on the line it is a part of. */
function isCursorAt(place: Element): boolean {
  const at = targetElement(shownGlass()?.querySelector(`.${CURSOR}`) ?? null);
  return at !== null && (at === place || at.contains(place) || place.contains(at));
}

/** Each place of the glass scrolled into view and pressed in its middle: the problems found, by its words, where it is
 * lower than a line of its own text, where the point pressed is outside the glass or another thing is shown there, or
 * where the press does not put the cursor on it. What a press opens is closed by ESC. */
export async function places(): Promise<string[]> {
  const problems: string[] = [];
  const all = [...(shownGlass()?.querySelectorAll<HTMLElement>(PLACES) ?? [])];
  for (const place of all) {
    const name = words(place) ?? place.className;
    if (!place.isConnected || place.getClientRects().length === 0 || name.startsWith(ADDS)) {
      continue;
    }
    place.scrollIntoView({ block: 'nearest', inline: 'nearest' });
    const line = Number.parseFloat(getComputedStyle(place).lineHeight);
    const { height } = place.getBoundingClientRect();
    if (height < line - EDGE_GRAIN) {
      problems.push(`${name} is ${height} pixels high, less than its line of ${line}`);
    }
    const pressed = targetElement(pressPoint(middle(place)));
    await lastAnswer;
    if (pressed === null || !(place === pressed || place.contains(pressed))) {
      problems.push(
        `the pointer in the middle of ${name} is on ${pressed ? (words(pressed) ?? pressed.className) : 'nothing'}`,
      );
    }
    if (subwindow()) {
      pressKey('Escape');
      await lastAnswer;
    }
    if (document.contains(place) && !isCursorAt(place)) {
      problems.push(`a click in the middle of ${name} leaves the cursor elsewhere`);
    }
    const glass = shownGlass();
    problems.push(...(glass ? legendInPlace(glass).map((problem) => `on ${name}, ${problem}`) : []));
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

/** The glass's drawing as it is shown: its text, a line each, and where its cursor is. */
export function drawing(): object {
  const shown = shownGlass()?.querySelector<HTMLElement>(`.${CHARACTER_GRID}`);
  if (!shown) {
    return { error: 'the glass shows no drawing' };
  }
  return { lines: shown.textContent.split('\n'), cursor: cursorCharacter(shown) };
}

/** A character of the glass's drawing scrolled into view and pressed, by the main button or the second: the drawing
 * then shown. */
export async function clickDrawing(at: [number, number], isSecond: boolean): Promise<object> {
  const shown = shownGlass()?.querySelector<HTMLElement>(`.${CHARACTER_GRID}`);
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
