// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
// The walks the tests take over a whole page by keys and clicks, each answering what it found wrong on the way.
import { ABOVE_TABS, CHARACTER_GRID, CURSOR, DROPDOWN, PAGE_BUTTONS } from '../classNames';
import { lastAnswer } from '../bridge';
import { RoleValues } from '../generated/descriptions';
import { UNSEEN_TAB } from '../shell/Subwindow';
import { roleClass } from '../widgets/Drawing';
import type { ChevronEnd } from '../widgets/Chevron';
import { COLUMN_BOX, COLUMN_ROW, COLUMN_STACK, FIELD } from '../widgets/scrolling';
import { DOWN, LEFT, RIGHT, UP, clickOn, pressKey, stepOnPage } from './inputs';
import { shownGlass } from '../shell/shownGlass';
import {
  FIELD_PLACE,
  TAB,
  chosenTab,
  cursorValueReads,
  isInside,
  textsUnderChevrons,
  unseenBecause,
} from './layoutRules';
import { COLUMN_NAME, EDGE_GRAIN, pageText, painted, subwindow, words } from './reading';

/** The glass's rows of columns, a dialog's where one is open, after a chevron at one end of each that has one is
 * clicked a number of times (after, or before where the number is less than nothing): each column's name, whether it is
 * shown and whether it lies whole inside the glass and its row, whether each end has columns past it, and the texts a
 * chevron stands over. */
export async function columns(chevrons: number): Promise<object> {
  const glass = shownGlass();
  if (!glass) {
    return { error: 'the glass is not shown' };
  }
  const rows = [...glass.querySelectorAll<HTMLElement>(`.${COLUMN_ROW}`)].filter(
    (row) => !row.closest(`.${UNSEEN_TAB}`),
  );
  const end = chevrons < 0 ? 'before' : 'after';
  for (let click = 0; click < Math.abs(chevrons); click += 1) {
    for (const row of rows) {
      const chevron = row.querySelector<HTMLElement>(`:scope > .chevron.${end}`);
      if (chevron && getComputedStyle(chevron).display !== 'none') {
        clickOn(chevron);
      }
    }
    await painted();
  }
  const box = glass.getBoundingClientRect();
  return rows.map((row) => {
    const area = row.querySelector<HTMLElement>(':scope > .columns')?.getBoundingClientRect() ?? box;
    return {
      more_before: row.hasAttribute('data-more-before'),
      more_after: row.hasAttribute('data-more-after'),
      columns: [...row.querySelectorAll<HTMLElement>('.column, .table-part')].map((column) => ({
        name: column.querySelector(COLUMN_NAME)?.textContent ?? '',
        is_shown: !column.hidden && column.getBoundingClientRect().width > 0,
        is_whole: isInside(column.getBoundingClientRect(), box) && isInside(column.getBoundingClientRect(), area),
      })),
      under_chevrons: textsUnderChevrons(row),
    };
  });
}

/** The most presses of one arrow before a walk gives up, past any row or line a page holds. */
const LONGEST_WALK = 400;

/** The place of the target in where the cursor stands, after the tab. */
const TARGET_PART = 1;

/** Where the glass's cursor stands: the tab shown, then the target of what it is on; in a drawing, which
 * is one target however its own cursor moves, also where its own cursor stands in what it shows. */
function cursorAt(): string {
  const glass = shownGlass();
  const cursor = glass?.querySelector(`.${CURSOR}`);
  const button = cursor?.closest(`.${PAGE_BUTTONS}`) ? cursor.textContent : '';
  const target = cursor?.closest('[data-target]')?.getAttribute('data-target') ?? button;
  return [chosenTab(glass) ?? '', target + drawingCursor()].join('|');
}

/** Where a drawing's own cursor stands, by the text before it, or by the dots of its outline where it is drawn as one,
 * and the text the drawing shows, which changes as it scrolls; none where the cursor is in no drawing. */
function drawingCursor(): string {
  const drawing = shownGlass()?.querySelector(`.${CHARACTER_GRID}.${CURSOR}`);
  const cell = drawing?.querySelector(`.${roleClass(RoleValues.Cursor)}`);
  if (!drawing || !cell) {
    return '';
  }
  if (cell instanceof SVGRectElement) {
    return `@${cell.getAttribute('x')},${cell.getAttribute('y')}:${drawing.textContent}`;
  }
  const before = document.createRange();
  before.setStart(drawing, 0);
  before.setEndBefore(cell);
  return `@${before.toString().length}:${drawing.textContent}`;
}

/** The line the glass's cursor stands on, where it is on a field: the whole line above the tabs, or the field's own. */
function cursorLine(): Element | null {
  const cursor = shownGlass()?.querySelector(`.${CURSOR}`);
  return cursor?.closest(`.${ABOVE_TABS}`) ?? cursor?.closest(`.${FIELD}`) ?? null;
}

/** Whether the glass's cursor is on one of the page's buttons in the line above the tabs, over which is the top bar. */
function isCursorOnButtonAbove(): boolean {
  return shownGlass()?.querySelector(`.${ABOVE_TABS} .${PAGE_BUTTONS} .${CURSOR}`) !== null;
}

/** Whether two fields are in different boxes of one stack of boxes. */
function isInAnotherBox(field: Element, other: Element | null | undefined): boolean {
  const stack = field.closest(`.${COLUMN_STACK}`);
  const isInStack = stack !== null && other?.closest(`.${COLUMN_STACK}`) === stack;
  return isInStack && other.closest(`.${COLUMN_BOX}`) !== field.closest(`.${COLUMN_BOX}`);
}

/** What the glass shows around its cursor: the side and the tab; and the target the cursor is on. */
const shownAround = (at: string) => at.split('|').slice(0, TARGET_PART).join('|');

const targetOf = (at: string) => (at.split('|')[TARGET_PART] ?? '').split('@')[0];

/** Every control on the glass reached by the arrows from where its cursor stands, and from there back: Up to the top
 * and Down to the bottom, then at each place met so, its row walked Right to its end, Down and back Up at each step
 * (on the top row the row over it walked too, as Arrange's headers stand over its scenes' row but not over the Scenes
 * column), and Left to its start, the cursor brought back to that place; at last back to the start. A control counts
 * as reached where the cursor stands
 * on it or on what holds it (a gauge's field, a play button's cell), on the side and tab the page opened on, or on a
 * tab or a side itself. Answers the controls never reached, by their words, and the places not led back from. */
export async function reach(): Promise<object> {
  const start = cursorAt();
  const controls = controlsOnGlass();
  const reached = new Set([targetOf(start)]);
  const step = async (key: string): Promise<string> => {
    await stepOnPage(key);
    const at = cursorAt();
    if (isCursorOnTab() || shownAround(at) === shownAround(start)) {
      reached.add(targetOf(at));
    }
    return at;
  };
  const toEnd = async (key: string, from: string): Promise<string[]> => {
    const passed = [from];
    while (passed.length < LONGEST_WALK) {
      const at = await step(key);
      if (at === passed[passed.length - 1]) {
        break;
      }
      passed.push(at);
    }
    return passed;
  };
  const walkTo = async (line: string[], from: string, index: number): Promise<string> => {
    let at = from;
    const distance = index - line.indexOf(from);
    for (let count = 0; count < Math.abs(distance); count += 1) {
      at = await step(distance > 0 ? DOWN : UP);
    }
    return at;
  };
  // Away from a place to the end and back again until there, so that a column met along a row is walked too; back on
  // the first field of the place's line of two, where a line of one lies on the way, Right leads to the place.
  const awayAndBack = async (from: string, away: string, back: string): Promise<boolean> => {
    const line = cursorLine();
    let at = (await toEnd(away, from)).pop() ?? from;
    for (let count = 0; at !== from && count < LONGEST_WALK; count += 1) {
      const next = await step(line !== null && cursorLine() === line ? RIGHT : back);
      if (next === at) {
        break;
      }
      at = next;
    }
    return at === from;
  };
  // Up from a place, the row met there walked Right to its end and back Left (not a row of tabs, along which the tab
  // shown changes), and Down to the place again.
  const rowOver = async (from: string): Promise<boolean> => {
    const over = await step(UP);
    if (over === from) {
      return true;
    }
    const along = isCursorOnTab() ? [over] : await toEnd(RIGHT, over);
    for (let count = 1; count < along.length; count += 1) {
      await step(LEFT);
    }
    return (await step(DOWN)) === from;
  };
  const top = (await toEnd(UP, start)).pop() ?? start;
  const line = await toEnd(DOWN, top);
  const stuck: string[] = [];
  let at = line.at(-1) ?? top;
  for (let index = line.length - 1; index >= 0 && stuck.length === 0; index -= 1) {
    at = await walkTo(line, at, index);
    let rowEnd = at;
    for (let count = 0; count < LONGEST_WALK; count += 1) {
      const next = await step(RIGHT);
      if (next === rowEnd) {
        break;
      }
      rowEnd = next;
      if (!(await awayAndBack(rowEnd, DOWN, UP))) {
        stuck.push(`the column under ${rowEnd}`);
      }
      if (index === 0 && !isCursorOnButtonAbove() && !(await rowOver(rowEnd))) {
        stuck.push(`the row over ${rowEnd}`);
      }
    }
    at = (await toEnd(LEFT, rowEnd)).pop() ?? at;
    // A page opened on a tab after the first (a mixer's) comes back to its line by Right.
    for (let count = 0; !line.includes(at) && count < LONGEST_WALK; count += 1) {
      at = await step(RIGHT);
    }
    if (!line.includes(at)) {
      stuck.push(`the row of ${line[index]}, left at ${at}`);
    }
  }
  if (stuck.length === 0 && (await walkTo(line, at, line.indexOf(start))) !== start) {
    stuck.push('the way back to the start');
  }
  const missing = controls.filter((control) => !control.holders.some((holder) => reached.has(holder)));
  return { missing: [...new Set(missing.map((control) => control.name))], stuck };
}

/** Every control on the glass, by its words, with the targets that hold it, itself first. */
function controlsOnGlass(): { name: string; holders: string[] }[] {
  return [...(shownGlass()?.querySelectorAll<HTMLElement>('[data-target]') ?? [])].map((element) => {
    const holders: string[] = [];
    for (let at: Element | null = element; at; at = at.parentElement?.closest('[data-target]') ?? null) {
      holders.push(at.getAttribute('data-target') ?? '');
    }
    return { name: words(element) ?? element.className, holders };
  });
}

/** Whether the glass's cursor is on a tab or a side. */
function isCursorOnTab(): boolean {
  return shownGlass()?.querySelector(`.${CURSOR}`)?.matches(TAB) ?? false;
}

/** Whether the cursor, moved by an arrow from a field, landed where the fields stand say: Up and Down on the next
 * line of the field's own column where it has one, else on a field of another box of its stack or of a band above or below (Up else on a tab, and Down
 * on one from the line above the tabs), never on another column of the field's own band; Left and Right in the field's
 * own band. */
function isRightLanding(field: Element, key: string, landed: Element | null | undefined): boolean {
  const band = field.closest(`.${COLUMN_ROW}`);
  const line = field.closest(`.${FIELD}`);
  const own = [...(field.closest('.column')?.querySelectorAll(`.${FIELD}`) ?? [])];
  const at = own.findIndex((each) => each === line);
  const next = key === UP ? own[at - 1] : key === DOWN ? own[at + 1] : undefined;
  const landedBand = landed?.closest(`.${COLUMN_ROW}`);
  if (key === LEFT || key === RIGHT) {
    return landedBand === band;
  }
  if (next) {
    return landed?.closest(`.${FIELD}`) === next;
  }
  const isBesideTabs = key === UP || field.closest(`.${ABOVE_TABS}`) !== null;
  const isAcross = landedBand !== band || isInAnotherBox(field, landed);
  return isAcross || landed === field || (isBesideTabs && !!landed?.matches(TAB));
}

/** Whether the cursor can stand on an element as the glass is now: once the walk has gone over another of a tab's
 * items, that item's columns stand in place of the ones before. */
function isFieldPlace(element: Element): boolean {
  return element.isConnected && element.matches(FIELD_PLACE);
}

/** What the words of a row that adds an item to a tab's list start with. */
const ADDS = '+';

/** Whether a field is the row that adds an item to a tab's list. */
function isAddRow(field: Element): boolean {
  return field.querySelector('.label')?.textContent.startsWith(ADDS) ?? false;
}

/** Each arrow pressed once from each field on the glass, the walk going on from where each lands while that field
 * has an arrow left to press, a field clicked on its label, which changes no value (its dropdown, if it opens one,
 * closed), only where the walk starts anew, and never the row that adds an item, whose click adds one: the problems
 * found where the cursor lands against the rule of moving by where fields are. */
export async function arrows(): Promise<string[]> {
  const fields = [...(shownGlass()?.querySelectorAll<HTMLElement>(FIELD_PLACE) ?? [])];
  const untried = new Map<Element, string[]>(fields.map((field) => [field, [UP, DOWN, LEFT, RIGHT]]));
  const problems: string[] = [];
  const cursorAtGlass = () => shownGlass()?.querySelector(`.${CURSOR}`);
  let at = cursorAtGlass();
  for (const field of fields) {
    let from: Element | null | undefined = field;
    while (from && isFieldPlace(from)) {
      const key = untried.get(from)?.shift();
      if (!key) {
        break;
      }
      if (at !== from) {
        if (isAddRow(from)) {
          break;
        }
        clickOn(from.querySelector('.label') ?? from);
        await lastAnswer;
        if (subwindow()) {
          pressKey('Escape');
        }
      }
      await stepOnPage(key);
      at = cursorAtGlass();
      if (!isRightLanding(from, key, at)) {
        problems.push(`${key} from ${words(from)} lands on ${words(at) ?? at?.textContent}`);
      }
      const glass = shownGlass();
      if (glass) {
        problems.push(...cursorValueReads(glass));
      }
      from = at;
    }
  }
  return problems;
}

/** Each choice field on the glass clicked open and closed by ESC: the problems found, by the field's label, where its
 * dropdown does not open with choices next to it, each shown whole, the page under it changes, or ESC leaves it
 * open. */
export async function dropdowns(): Promise<string[]> {
  const fields = [...(shownGlass()?.querySelectorAll(FIELD_PLACE) ?? [])].filter((field) =>
    field.querySelector('.picker-mark'),
  );
  const problems: string[] = [];
  for (const field of fields) {
    const label = words(field) ?? '';
    const glass = shownGlass();
    const before = glass && pageText(glass);
    clickOn(field);
    await lastAnswer;
    const shown = subwindow();
    if (!shown || shown.rows.length === 0 || !shown.is_in_place || shown.cut.length > 0) {
      problems.push(`${label} opens ${JSON.stringify(shown)}`);
    }
    if (shownGlass() !== glass || (glass && pageText(glass)) !== before) {
      problems.push(`${label}'s dropdown changes the page`);
    }
    // Down past the rows the dropdown shows, each press sent without waiting for the answer to the one before, as a key
    // held down sends them: its cursor's row stays in view. An answer applied has drawn the page and scrolled the row
    // into view, so no frame is waited for.
    for (let row = 0; row < (shown?.rows.length ?? 0); row += 1) {
      pressKey('ArrowDown');
    }
    await lastAnswer;
    const frame = document.querySelector(`.${DROPDOWN}`)?.getBoundingClientRect();
    const cursorRow = document.querySelector(`.${DROPDOWN} .table-row.${CURSOR}`)?.getBoundingClientRect();
    if (
      frame &&
      cursorRow &&
      (cursorRow.top < frame.top - EDGE_GRAIN || cursorRow.bottom > frame.bottom + EDGE_GRAIN)
    ) {
      problems.push(`Down past the end of ${label}'s dropdown leaves its cursor out of view`);
    }
    pressKey('Escape');
    await lastAnswer;
    if (subwindow()) {
      problems.push(`ESC leaves the dropdown of ${label} open`);
    }
  }
  return problems;
}

/** The glass's row of tabs after a chevron at one end of it is clicked a number of times (after, or before where the
 * number is less than nothing): the tabs it shows, whether its chevron before and after them is seen, and whether the
 * row fits the glass. */
export async function tabEnds(chevrons: number): Promise<object> {
  const row = shownGlass()?.querySelector<HTMLElement>('.tabs-row');
  if (!row) {
    return { error: 'no row of tabs is on the glass' };
  }
  const chevronAt = (end: ChevronEnd) => row.querySelector<HTMLElement>(`:scope > .chevron.${end}`);
  const isSeen = (end: ChevronEnd) => {
    const chevron = chevronAt(end);
    return chevron !== null && unseenBecause(chevron, row) === null;
  };
  const end = chevrons < 0 ? 'before' : 'after';
  for (let click = 0; click < Math.abs(chevrons); click += 1) {
    const chevron = chevronAt(end);
    if (chevron && isSeen(end)) {
      clickOn(chevron);
    }
    await painted();
  }
  const glass = shownGlass();
  if (!glass) {
    return { error: 'no glass is shown after the chevrons' };
  }
  const tabs = [...row.querySelectorAll<HTMLElement>('.tab:not([hidden]) .tab-title')];
  return {
    tabs: tabs.map((tab) => tab.textContent),
    before: isSeen('before'),
    after: isSeen('after'),
    fits: isInside(row.getBoundingClientRect(), glass.getBoundingClientRect()),
  };
}
