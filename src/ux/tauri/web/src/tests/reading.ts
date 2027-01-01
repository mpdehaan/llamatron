// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
// What the tests read of the page once it has painted: its regions, bars, lists, fields, drawings and cursors as the
// person sees them.
import { lastAnswer } from '../bridge';
import {
  ABOVE_TABS,
  CHARACTER_GRID,
  CONTEXT_BAR,
  CONTEXT_CELL,
  CURSOR,
  CUT_PATH,
  CUT_TEXT,
  DROPDOWN,
  FILTER,
  GLASS_STACK,
  PAGE_HEADER,
  SET_NAME,
  SIDEBAR_HEADING,
  SIDEBAR_LIST,
  STATUS,
  SUBWINDOW,
  TABS_AND_BUTTONS,
  TOGGLE,
  TOP_BAR,
  WINDOW_GLASS,
} from '../classNames';
import { LandingKindValues, type Role, RoleValues } from '../generated/descriptions';
import { targetElement } from '../input';
import { SETTINGS_WINDOW, SHADE, UNSEEN_TAB, anchorOf, blockOf, leftEdgeOf, rightEdgeOf } from '../shell/Subwindow';
import { cellDots, roleClass } from '../widgets/Drawing';
import { BOX_BUTTONS } from '../widgets/BoxButtons';
import { ACROSS, DRAG_ONTO } from '../widgets/dragMarks';
import { PANEL_HEAD } from '../widgets/PartPanel';
import { TILE_CELL, TILE_TYPE } from '../widgets/PartTiles';
import { HALF } from '../widgets/sheet';
import { characterSize } from '../widgets/room';
import {
  COLUMN_HEADING,
  FIELD,
  SCROLL_AREA,
  SCROLL_BLOCK,
  SCROLL_MARK,
  TAB_ROW,
  boxOfShown,
} from '../widgets/scrolling';
import { CUT, TAB, chosenTab, titleOf, brokenRules, dialogTabsWhole, idleRules, isInside, pairs } from './layoutRules';
import { shownGlass } from '../shell/shownGlass';

/** The page's regions, by the names the door reports them under; the glass the person sees is reported beside them. */
const REGIONS = {
  top_bar: `.${TOP_BAR}`,
  context_bar: `.${CONTEXT_BAR}`,
  sidebar: '.sidebar',
  glass_stack: `.${GLASS_STACK}`,
  sidebar_list: `.${SIDEBAR_LIST}`,
};

/** How far apart, in the page's pixels, two edges may stand and be one edge: below a device pixel's rounding. */
export const EDGE_GRAIN = 0.5;

/** The buttons under a pattern's notes that open a box. */
const BOX_BUTTON = `.${BOX_BUTTONS} > [data-target]`;

/** The heading of a box with a switch. */
const SWITCHED_HEADING = `.${COLUMN_HEADING}[data-target]`;

/** The words a thing on the page is pointed at by: a tab's title, a field's label, the heading of a box with a switch, a
 * table's cell, a name, a button, a pattern in a clip's row or the heading of a box that takes a press. */
const WORDS = [
  '.tab-title, .label, .cell, .name, .button-word, .pattern-name, .add-pattern, [data-press-target]',
  `${SWITCHED_HEADING} > :first-child, ${BOX_BUTTON}`,
].join(', ');

/** The style of an outline drawn as a solid line, and the overflow of a box that cuts off nothing. */
const OUTLINE_SOLID = 'solid';

const OVERFLOW_SHOWN = 'visible';

type Box = { left: number; top: number; width: number; height: number };

export function boxOf(element: Element | null | undefined): Box | null {
  const box = element?.getBoundingClientRect();
  return box ? { left: box.left, top: box.top, width: box.width, height: box.height } : null;
}

function regions(): object {
  const named = Object.entries(REGIONS).map(([name, selector]): [string, Box | null] => [
    name,
    boxOf(document.querySelector(selector)),
  ]);
  return { ...Object.fromEntries(named), glass: boxOf(shownGlass()) };
}

/** The last answer that the page has painted. */
let paintedAnswer = lastAnswer;

/** Resolves once the last answer is painted, one that the page asked for as it drew the answer before it included, such
 * as after it measured the room for a drawing. */
export async function answersPainted(): Promise<void> {
  while (paintedAnswer !== lastAnswer) {
    paintedAnswer = lastAnswer;
    await paintedAnswer;
    await painted();
  }
}

/** The next frame: when its callback ran, before style, layout and paint, and when a message posted from it ran,
 * after them. */
export function painted(): Promise<{ frame: number; end: number }> {
  return new Promise((resolve) =>
    requestAnimationFrame(() => {
      const frame = performance.now();
      const channel = new MessageChannel();
      channel.port1.onmessage = () => {
        resolve({ frame, end: performance.now() });
      };
      channel.port2.postMessage(null);
    }),
  );
}

/** What the type of a part on its tile is pointed at by, after the title of the part's tab. */
const TYPE_OF_TAB = ' type';

/** The words of a thing on the page. */
export function words(element: Element | null | undefined): string | null {
  if (element?.matches(`.${TILE_CELL}`)) {
    return titleOf(element);
  }
  const cellOfType = element?.matches(`.${TILE_TYPE}`) && element.closest(`.${TILE_CELL}`);
  if (cellOfType) {
    return `${titleOf(cellOfType)}${TYPE_OF_TAB}`;
  }
  const named = element?.matches(WORDS) ? element : element?.querySelector(WORDS);
  return named?.textContent ?? null;
}

/** What a press on the page takes: a place, or the heading of a box that takes the presses of one. */
const PRESSABLE = '[data-target], [data-press-target]';

/** The lines of fields at the top of a page, over its tabs. */
export const LINES_OVER_TABS = `.${PAGE_HEADER}, .${ABOVE_TABS}`;

/** The thing a person would point at by its words, in an open dropdown, which is over everything, then on the
 * glass they see, the lines over its tabs after the rest, then in the sidebar; or in the sidebar before the glass, where
 * it is asked. */
export function named(text: string, first: 'glass' | 'sidebar' = 'glass'): HTMLElement | undefined {
  const glass = shownGlass();
  const sidebar = document.querySelector('.sidebar');
  const dropdown = document.querySelector(`.${DROPDOWN}`);
  const regions = [dropdown, ...(first === 'sidebar' ? [sidebar, glass] : [glass, sidebar])];
  const targets = regions.flatMap((region) => [...(region?.querySelectorAll<HTMLElement>(PRESSABLE) ?? [])]);
  const sharing = targets.filter((element) => words(element) === text);
  return sharing.find((element) => !element.closest(LINES_OVER_TABS)) ?? sharing[0];
}

/** The size of the shown glass's type, in pixels, and the layout rules it breaks. */
export function glassType(): object {
  const glass = shownGlass();
  return { size: glass ? Number.parseFloat(getComputedStyle(glass).fontSize) : 0, layout: brokenRules() };
}

/** Every element of the window, in the page's order, by its kind, with its box. */
export function parts(): { name: string; box: Box | null }[] {
  const elements = [...document.body.querySelectorAll('*')];
  // A drawing's shapes are SVG elements, whose class is read as an attribute.
  return elements.map((each) => ({ name: each.getAttribute('class') ?? each.tagName, box: boxOf(each) }));
}

/** What draws a box of Arrange's grid, inside the margin the box has as its border. */
const DRAWN_BOX = '::before';

/** Whether a style draws an outline: a solid line of some width. */
function hasOutline(style: CSSStyleDeclaration): boolean {
  return style.outlineStyle === OUTLINE_SOLID && Number.parseFloat(style.outlineWidth) > 0;
}

/** What cuts the outline of a place marked as where a drag would be dropped, drawn round itself or round the box drawn
 * inside its margin: each box around the place that cuts off what overflows it, with the pixels cut at its left, right,
 * top and foot; null where the place has no outline. */
export function outlineCuts(place: HTMLElement): string[] | null {
  const [own, drawn] = [getComputedStyle(place), getComputedStyle(place, DRAWN_BOX)];
  const style = hasOutline(own) ? own : drawn;
  if (!place.classList.contains(DRAG_ONTO) || !hasOutline(style)) {
    return null;
  }
  const margin = style === own ? 0 : Number.parseFloat(own.borderTopWidth);
  const reach = Number.parseFloat(style.outlineWidth) + Number.parseFloat(style.outlineOffset) - margin;
  const box = place.getBoundingClientRect();
  const cuts: string[] = [];
  for (let around = place.parentElement; around; around = around.parentElement) {
    const room = around.getBoundingClientRect();
    const across = [room.left - box.left + reach, box.right + reach - room.right];
    const cut = [...across, room.top - box.top + reach, box.bottom + reach - room.bottom];
    if (getComputedStyle(around).overflow !== OVERFLOW_SHOWN && Math.max(...cut) > EDGE_GRAIN) {
      cuts.push(`${around.className} ${cut.join(' ')}`);
    }
  }
  return cuts;
}

/** Whether a move's bar stands on the edge of the place dragged onto that its kind names, after it or before it: its
 * middle nearer that edge than half the place's size, by the place's height for a bar across a row, by its width for
 * a bar down a column. */
export function isBarOnEdge(bar: Element, onto: HTMLElement): boolean {
  const [line, place] = [bar.getBoundingClientRect(), onto.getBoundingClientRect()];
  const [middle, start, size] = bar.classList.contains(ACROSS)
    ? [line.top + line.height * HALF, place.top, place.height]
    : [line.left + line.width * HALF, place.left, place.width];
  const edge = bar.classList.contains(LandingKindValues.After) ? start + size : start;
  return Math.abs(middle - edge) < size * HALF;
}

/** A drawing on the glass that takes the pointer. */
export const DRAWING = `.${CHARACTER_GRID}[data-target]`;

/** The middle of a character of a drawing, by its line and column, where a click on it lands. */
export function characterMiddle(drawing: HTMLElement, [line, column]: [number, number]): [number, number] {
  const [box, cell, style] = [drawing.getBoundingClientRect(), characterSize(drawing), getComputedStyle(drawing)];
  const left = box.left + Number.parseFloat(style.paddingLeft) - drawing.scrollLeft + column * cell.width;
  const top = box.top + Number.parseFloat(style.paddingTop) - drawing.scrollTop + line * cell.height;
  return middleOf({ left, top, width: cell.width, height: cell.height });
}

/** The roles of the lines a drawing draws down at the left of its steps. */
const STEP_LINE_ROLES: Role[] = [RoleValues.StepLine, RoleValues.BeatLine, RoleValues.GroupLine, RoleValues.BarLine];

/** The lines a drawing draws at the left of its steps, each by the column it runs through and the lines of text it
 * runs down from and to. */
export function drawnStepLines(drawing: HTMLElement): { column: number; top: number; bottom: number }[] {
  const dots = cellDots();
  const selector = STEP_LINE_ROLES.map((role) => `.${roleClass(role)}`).join(', ');
  const lines = drawing.querySelectorAll<SVGLineElement>(selector);
  return [...lines].map((line) => {
    const lineAt = (end: string) => Math.floor(Number(line.getAttribute(end)) / dots.down);
    const column = Math.floor(Number(line.getAttribute('x1')) / dots.across);
    return { column, top: lineAt('y1'), bottom: lineAt('y2') };
  });
}

/** The notes a drawing draws as boxes, each by its line and the columns it reaches from and to. */
export function drawnNotes(drawing: HTMLElement): { line: number; left: number; right: number }[] {
  const dots = cellDots();
  const boxes = drawing.querySelectorAll<SVGRectElement>(`.${roleClass(RoleValues.Note)}`);
  return [...boxes].map((box) => {
    const at = (name: string) => Number(box.getAttribute(name));
    const right = (at('x') + at('width')) / dots.across;
    return { line: Math.floor(at('y') / dots.down), left: at('x') / dots.across, right };
  });
}

/** The status over the page, none where nothing is told: its words, the whole of them under the pointer, whether it is
 * a refusal, whether any of its words are cut, and whether a person sees it, nothing over it. */
export function status(): object | null {
  const shown = document.querySelector<HTMLElement>(`.${GLASS_STACK} > .${STATUS}`);
  const words = shown?.querySelector<HTMLElement>(`.${CUT_PATH}`);
  if (!shown || !words) {
    return null;
  }
  const parts = [...words.querySelectorAll<HTMLElement>(`.${CUT_TEXT}`)];
  return {
    text: words.textContent,
    title: words.title,
    is_refusal: shown.classList.contains('refusal'),
    is_cut: parts.some((part) => part.scrollWidth > part.clientWidth),
    is_seen: isDrawnOver(shown),
  };
}

/** Whether nothing is drawn over a thing that takes no press, which the web engine's hit test passes over: no dialog
 * and no dropdown is over its middle. */
function isDrawnOver(thing: HTMLElement): boolean {
  const [x, y] = middle(thing);
  const onTop = document.elementFromPoint(x, y);
  return onTop?.closest(`.${DROPDOWN}`) === null;
}

/** The buttons of the things on the context bar, from its left: the word of a thing's kind, the thing's name, the
 * whole of it under the pointer, whether that is cut, and whether the thing's page is the page shown. */
export function contextBar(): object[] {
  return [...document.querySelectorAll<HTMLElement>(`.${CONTEXT_CELL}`)].map((cell) => {
    const name = cell.querySelector<HTMLElement>(`.${CUT_TEXT}`);
    return {
      kind: cell.querySelector('.context-kind')?.textContent ?? '',
      name: name?.textContent ?? '',
      title: name?.title ?? '',
      is_cut: name !== null && name.scrollWidth > name.clientWidth,
      is_shown: cell.classList.contains('shown'),
    };
  });
}

/** A field on the glass by its label: the value it shows, whether its switch is on, and whether the status shows a
 * refusal. */
export function field(label: string): object {
  const rows = [...(shownGlass()?.querySelectorAll(`.${FIELD}, ${SWITCHED_HEADING}`) ?? [])];
  const row = rows.find((each) => words(each) === label);
  return {
    value: row?.querySelector('.value')?.textContent ?? null,
    is_on: Boolean(row?.querySelector(`.${TOGGLE}.on`)),
    is_refused: document.querySelector('.status.refusal') !== null,
  };
}

/** The words of whatever the cursor is on, on the glass (else of the box of Arrange it stands in, as a half of a track's
 * header does) and in the sidebar, whether the glass's is in view inside the area it scrolls in, where it is in one, and
 * the sidebar's inside the area its list scrolls in; whether the filter box has the caret; and what the cursor of each
 * bar of buttons is on. */
export function cursor(): { text: string | null; arrange_cell: object | null; [part: string]: unknown } {
  const row = document.querySelector(`.${SIDEBAR_LIST} .${CURSOR}`);
  const area = row?.closest(`.${SCROLL_AREA}`);
  const isInView = row && area ? isInside(row.getBoundingClientRect(), area.getBoundingClientRect()) : false;
  const onLine = document.querySelector<HTMLElement>(`.${CONTEXT_BAR} .${CURSOR}`);
  const grid = shownGlass()?.querySelector<HTMLElement>('.arrange-grid');
  const cell = grid?.querySelector<HTMLElement>(`.${CURSOR}`);
  const shown = shownGlass()?.querySelector<HTMLElement>(`.${CURSOR}`);
  const shownArea = shown?.closest(`.${SCROLL_AREA}`);
  return {
    text: words(shown) ?? words(shown?.closest(ARRANGE_PLACES)),
    is_in_view: shown && shownArea ? isInside(boxOfShown([shown]), shownArea.getBoundingClientRect()) : true,
    arrange_cell:
      grid && cell
        ? {
            target: cell.dataset.target ?? '',
            text: cell.textContent,
            is_seen: isInside(cell.getBoundingClientRect(), grid.getBoundingClientRect()),
          }
        : null,
    sidebar: words(row),
    is_sidebar_in_view: isInView,
    is_in_box: document.activeElement?.classList.contains(FILTER) ?? false,
    top_bar: topBarCursor(),
    context_bar: onLine && (onLine.textContent || onLine.title),
    foot: document.querySelector<HTMLElement>(`.sidebar-foot .${CURSOR}`)?.dataset.action ?? null,
    page_button: document.querySelector<HTMLElement>(`.page-buttons .${CURSOR}`)?.dataset.action ?? null,
  };
}

/** Whether a glass is in a window of settings, over the page. */
function isInWindow(glass: HTMLElement): boolean {
  return glass.closest(`.${SETTINGS_WINDOW}`) !== null;
}

/** The titles of the page's own tabs drawn without an icon; those of a window of settings, and the names of a part's
 * tabs in its panel, have none. */
function tabsWithoutIcon(): string[] {
  const glass = shownGlass();
  if (!glass || isInWindow(glass)) {
    return [];
  }
  const tabs = glass.querySelectorAll<HTMLElement>(`.${TABS_AND_BUTTONS} .tab`);
  return [...tabs].filter((tab) => !tab.querySelector('.icon')).map((tab) => tab.textContent);
}

/** Whether an element shows at its middle, nothing drawn over it there. */
function showsAtItsMiddle(element: Element, area: DOMRect): boolean {
  const [x, y] = middle(element);
  const isInArea = x > area.left && x < area.right && y > area.top && y < area.bottom;
  const onTop = isInArea ? document.elementFromPoint(x, y) : null;
  return onTop !== null && element.contains(onTop);
}

/** How the page area is covered: whether the glass the person sees lies whole inside it, how far the area or that
 * glass is scrolled, how many of Arrange's headers and cells show through a page over it, none counted around a window of
 * settings, whether Arrange is the page shown, what the page shown is, empty on Arrange, and the names of the things on
 * the context bar. */
export function covering(): object {
  const stack = document.querySelector<HTMLElement>(`.${GLASS_STACK}`);
  const glass = shownGlass();
  if (!stack || !glass) {
    return { error: 'the glass is not shown' };
  }
  const area = stack.getBoundingClientRect();
  const arrange = isInWindow(glass) ? [] : [...document.querySelectorAll('.arrange-grid [data-target]')];
  const isOnArrange = glass.querySelector('.arrange-grid') !== null;
  return {
    is_inside: isInside(glass.getBoundingClientRect(), area),
    scrolled: stack.scrollLeft + stack.scrollTop + glass.scrollLeft + glass.scrollTop,
    arrange_shown: arrange.filter((element) => showsAtItsMiddle(element, area)).length,
    is_on_arrange: isOnArrange,
    caption: isOnArrange ? '' : captionOf(glass),
    on_line: [...document.querySelectorAll<HTMLElement>(`.${CONTEXT_CELL} .${CUT_TEXT}`)].map((name) => name.title),
  };
}

/** What a page is, its kind before its name ("Track: bass"), by its place on the context bar; by the titles of its
 * tabs where it has no place there, as the pages of settings. */
function captionOf(glass: HTMLElement): string {
  const cell = document.querySelector(`.${CONTEXT_CELL}.shown`);
  const words = [cell?.querySelector('.context-kind'), cell?.querySelector(`.${CUT_TEXT}`)];
  const tabs = [...glass.querySelectorAll(TAB)].filter((tab) => !tab.closest(`.${UNSEEN_TAB}`));
  const texts = cell ? words.map((each) => each?.textContent) : tabs.map(titleOf);
  return texts.join(': ');
}

/** What names a column: its heading or first label, or a table's part's first row's first cell. */
export const COLUMN_NAME = '.column-heading, .label, .table-row:not(.heading) .cell';

/** Every button and icon round the page that does something when clicked, by its words or its classes, that says
 * nothing under the pointer, a text box not one; then every bar's button that shows no word beside its icon. */
function untitled(): string[] {
  // The words of the things on the context bar and in the sidebar's list say what they are.
  const worded = `.glass, .${SIDEBAR_LIST}, .${CONTEXT_CELL}`;
  const clickable = [...document.querySelectorAll<HTMLElement>('[data-action], [data-target]')];
  const silent = clickable
    .filter((element) => !element.closest(worded) && !(element instanceof HTMLInputElement) && !element.title)
    .map((element) => element.textContent || element.className);
  const wordless = [...document.querySelectorAll<HTMLElement>('.bar-button')]
    .filter((button) => !button.querySelector('.button-word')?.textContent)
    .map((button) => `${button.dataset.action ?? button.className} has no word`);
  // Every button drawn as its icon alone, on the glass too, says what it does under the pointer.
  const iconOnly = clickable
    .filter((element) => element.querySelector('.icon') && !element.innerText.trim() && !element.title)
    .map((element) => `${element.className} is an icon with nothing under the pointer`);
  return [...silent, ...wordless, ...iconOnly];
}

/** What the glass shows: every word on it, the tab chosen, the labels of its fields and table rows, and
 * whether the cursor's row is inside the tab box. */
export function shown(): object {
  const glass = shownGlass();
  const tabBox = glass?.querySelector('.tab-frame')?.getBoundingClientRect();
  const cursorRow = glass?.querySelector(`.tab-frame .${CURSOR}`);
  const cursor = cursorRow?.getBoundingClientRect();
  return {
    is_cursor_seen: !cursor || !tabBox || isInside(cursor, tabBox),
    text: glass ? pageText(glass) : '',
    chosen: chosenTab(glass),
    labels: [...(glass?.querySelectorAll('.label') ?? [])].map((label) => label.textContent),
  };
}

/** The top bar's things from left to right, each by its name (the set's file, or a button's action) with its box. */
function topBar(): object[] {
  const things = [...document.querySelectorAll<HTMLElement>(`.${TOP_BAR} :is(.${SET_NAME}, [data-action])`)];
  // A thing without an action by its own class alone, not a mark such as the cursor that it carries for a while.
  const name = (thing: HTMLElement) => thing.dataset.action ?? thing.classList[0];
  const shown = things.filter((thing) => thing.getClientRects().length > 0);
  return shown.map((thing) => ({ name: name(thing), box: boxOf(thing) }));
}

/** The top bar's things shown, and the glass's color, which its paint roller steps. */
export function topBarShown(): object {
  return { things: topBar(), glass: document.documentElement.dataset.glass };
}

/** The sidebar's heading, the words of its list's rows, its groups' headings left out, and the boxes of its filter box
 * and of the filter box's row. */
export function sidebar(): object {
  const heading = document.querySelector(`.${SIDEBAR_HEADING}`)?.textContent ?? '';
  const lines = [...document.querySelectorAll('.sidebar .table-row:not(.heading)')];
  const isGroupHeading = (line: Element) => line.classList.contains('group-heading');
  const rows = lines.filter((line) => !isGroupHeading(line)).map((row) => row.textContent);
  // The group headings standing above the list's first row, which the keys pass on their way up from it.
  const headingsAbove = Math.max(
    lines.findIndex((line) => !isGroupHeading(line)),
    0,
  );
  const filter = boxOf(document.querySelector(`.sidebar .${FILTER}`));
  // The scroll mark's track and block where the mark shows, none where it is not drawn.
  const shownBox = (element: Element | null) => (element?.getClientRects().length ? boxOf(element) : null);
  const track = shownBox(document.querySelector(`.sidebar .${SCROLL_MARK}`));
  const block = shownBox(document.querySelector(`.sidebar .${SCROLL_BLOCK}`));
  // How far right the rows' pictures reach, none where no row shows one.
  const icons = [...document.querySelectorAll('.sidebar .row-icon .icon')].map((icon) => icon.getBoundingClientRect());
  const iconsRight = icons.length > 0 ? Math.max(...icons.map((icon) => icon.right)) : null;
  return {
    heading,
    rows,
    headings_above: headingsAbove,
    filter,
    list: boxOf(document.querySelector(`.${SIDEBAR_LIST}`)),
    track,
    block,
    icons_right: iconsRight,
  };
}

/** Every name on the glass: its text, what it carries for the mouse-over, and whether it is cut. */
export function names(): object[] {
  const shown = [...(shownGlass()?.querySelectorAll<HTMLElement>('.name') ?? [])];
  return shown.map((name) => ({
    text: name.textContent,
    title: name.title,
    is_cut: name.scrollWidth > name.clientWidth,
    ends_in_cut: getComputedStyle(name).textOverflow === CUT,
  }));
}

/** Each of Arrange's cells that show a "+", which add a track or a scene: how far its "+" stands from its cell's
 * middle, across and down, in pixels. */
export function pluses(): object[] {
  const cells = [...(shownGlass()?.querySelectorAll<HTMLElement>('.add[data-target]') ?? [])];
  return cells
    .filter((cell) => cell.textContent !== '')
    .map((cell) => {
      const text = document.createRange();
      text.selectNodeContents(cell);
      const [[plusX, plusY], [boxX, boxY]] = [
        middleOf(text.getBoundingClientRect()),
        middleOf(cell.getBoundingClientRect()),
      ];
      return { cell: cell.className, across: plusX - boxX, down: plusY - boxY };
    });
}

/** The places of Arrange's grid a drop can land on. */
const ARRANGE_PLACES = '.arrange-grid > [data-target]';

/** How far either side of the middle between two places, in pixels, a point is as near the one as the other: the width
 * of the line that parts the drum tracks from the others, which stands there. */
const EVEN_ROOM = 2;

/** Where a place's box, inside the room its border gives it, starts and ends across, to the part of a pixel. */
function acrossInsideBorder(element: HTMLElement): [number, number] {
  const [box, style] = [element.getBoundingClientRect(), getComputedStyle(element)];
  return [box.left + Number.parseFloat(style.borderLeftWidth), box.right - Number.parseFloat(style.borderRightWidth)];
}

/** Whether a place stands uncovered on the glass: its middle shows the place itself or a part of it, such as a half of a
 * track's header, not a place over it. */
function isUncovered(place: HTMLElement): boolean {
  const shown = targetElement(document.elementFromPoint(...middle(place)));
  return shown !== null && place.contains(shown);
}

/** Each pair of places of Arrange's grid side by side in one row, both uncovered, in order across. */
function neighbours(): [HTMLElement, HTMLElement][] {
  const places = [...(shownGlass()?.querySelectorAll<HTMLElement>(ARRANGE_PLACES) ?? [])].filter(isUncovered);
  return pairs(places).filter(([left, right]) => {
    const [one, other] = [left.getBoundingClientRect(), right.getBoundingClientRect()];
    return one.top === other.top && one.right <= other.left;
  });
}

/** Each point across the room between two places side by side on Arrange's grid where a drop would land on other than
 * the nearer of the two or a part of it, such as a half of a track's header, measured along the row's middle: the two places' targets and the point's distance from the
 * first's box. */
export function gaps(): object[] {
  return neighbours().flatMap(([left, right]) => {
    const [[, from], [to]] = [acrossInsideBorder(left), acrossInsideBorder(right)];
    const [, down] = middle(left);
    const misses = [];
    for (let across = Math.ceil(from); across < to; across += 1) {
      const nearer = across - from < to - across ? left : right;
      const isEven = Math.abs(across - (from + to) * HALF) <= EVEN_ROOM;
      const landing = targetElement(document.elementFromPoint(across, down));
      if (!isEven && !(landing && nearer.contains(landing))) {
        misses.push({ from: left.dataset.target, to: right.dataset.target, at: across - from });
      }
    }
    return misses;
  });
}

/** The button or icon a person would point at by what it says under the pointer. */
export function titled(hint: string): HTMLElement | undefined {
  const clickable = [...document.querySelectorAll<HTMLElement>('[data-action], [data-target][title]')];
  return clickable.find((element) => element.title === hint);
}

/** The colors of the window's glass and of each dialog over it, from the back to the front. */
export function layerColors(): string[] {
  const layers = document.querySelectorAll(`.${WINDOW_GLASS}, .${SUBWINDOW}`);
  return [...layers].map((layer) => getComputedStyle(layer).backgroundColor);
}

type SubwindowShown = {
  title: string;
  rows: string[];
  is_in_place: boolean;
  width: number;
  height: number;
  cut: string[];
};

/** The subwindow that takes the keys: the dropdown open, which may be over a dialog, or else the dialog. */
function subwindowUnderKeys(): HTMLElement | null {
  return document.querySelector<HTMLElement>(`.${DROPDOWN}`) ?? document.querySelector<HTMLElement>(`.${SUBWINDOW}`);
}

/** Whether two boxes have one middle, across and down, to a pixel. */
function hasSameMiddle(one: DOMRect, other: DOMRect): boolean {
  const across = one.left + one.right - other.left - other.right;
  const down = one.top + one.bottom - other.top - other.bottom;
  return Math.abs(across) * HALF < 1 && Math.abs(down) * HALF < 1;
}

/** The page's part of the glass over the legend at the foot of the page shown. */
function roomOverLegend(): DOMRect | null {
  const stack = document.querySelector(`.${GLASS_STACK}`)?.getBoundingClientRect();
  const legend = [...document.querySelectorAll(`.${GLASS_STACK} > .glass > ${PAGE_LEGEND}`)].at(-1);
  if (!stack || !legend) {
    return null;
  }
  return new DOMRect(stack.left, stack.top, stack.width, legend.getBoundingClientRect().top - stack.top);
}

/** The subwindow over the page, a dialog or a dropdown: its title (a dropdown's is the words of the thing it opened
 * from), its shown rows' words, its size, what of it shows cut (layout rule 16), and whether it is where it belongs: a
 * dropdown just below or just above the thing it opened from, less than that thing's height away, lined up with it, and
 * at least as wide; a dialog inside the page's room over the legend, its middle at the room's. None where no subwindow
 * is open. */
export function subwindow(): SubwindowShown | null {
  const frame = subwindowUnderKeys();
  if (!frame) {
    return null;
  }
  const shownRows = [...frame.querySelectorAll('.table-row')].filter((row) => !row.closest(`.${UNSEEN_TAB}`));
  const rows = shownRows.map((row) => row.textContent);
  const box = frame.getBoundingClientRect();
  const shown = { rows, width: box.width, height: box.height, cut: dialogTabsWhole() };
  const anchor = frame.dataset.anchor ? anchorOf(frame.dataset.anchor) : null;
  if (!frame.dataset.anchor || !anchor) {
    const room = roomOverLegend();
    const isCentered = !!room && isInside(box, room) && hasSameMiddle(box, room);
    const isInPlace = isCentered && !frame.dataset.anchor && !!frame.closest(`.${SHADE}`);
    return { title: frame.querySelector('.subwindow-title')?.textContent ?? '', is_in_place: isInPlace, ...shown };
  }
  const under = anchor.getBoundingClientRect();
  const isWithin = (gap: number) => gap >= 0 && gap < under.height;
  const isNext = isWithin(box.top - under.bottom) || isWithin(under.top - box.bottom);
  const isAsWide = box.width > under.width - EDGE_GRAIN;
  const title = words(anchor) ?? anchor.textContent;
  return { title, is_in_place: isNext && isAsWide && isLinedUp(box, anchor), ...shown };
}

/** Whether two edges are at one place. */
const isSameEdge = (one: number, other: number) => Math.abs(one - other) < EDGE_GRAIN;

/** Whether a dropdown is lined up with the thing it opened from: its left edge on that thing's, or left of it with its
 * right edge on the glass's where it would not fit; one of a block's types with its right edge on the block's, or past
 * it with its left edge on the glass's where it would not fit. */
function isLinedUp(box: DOMRect, anchor: Element): boolean {
  const block = blockOf(anchor)?.getBoundingClientRect();
  if (block) {
    return isSameEdge(box.right, block.right) || (box.right > block.right && isSameEdge(box.left, leftEdgeOf(anchor)));
  }
  const { left } = anchor.getBoundingClientRect();
  return isSameEdge(box.left, left) || (box.left < left && isSameEdge(box.right, rightEdgeOf(anchor)));
}

/** The middle of a box, where a pointer is aimed at it. */
export function middleOf(box: Box): [number, number] {
  return [box.left + box.width * HALF, box.top + box.height * HALF];
}

/** The middle of an element's box. */
export function middle(element: Element): [number, number] {
  return middleOf(element.getBoundingClientRect());
}

/** The page's text on the glass, less its legend, whose keys follow the cursor as it goes onto a field. */
export function pageText(glass: HTMLElement): string {
  const copy = glass.cloneNode(true);
  if (copy instanceof HTMLElement) {
    copy.querySelector(PAGE_LEGEND)?.remove();
  }
  return copy.textContent ?? '';
}

/** The legend at the foot of the page's glass. */
const PAGE_LEGEND = '.page-legend';

/** The action of the top bar's button under the keys' cursor; none while the keys are elsewhere. */
export function topBarCursor(): string | null {
  return document.querySelector<HTMLElement>(`.${TOP_BAR} .${CURSOR}`)?.dataset.action ?? null;
}

/** The titles of the glass's tabs, in their row's order. */
function tabTitles(): string[] {
  return [...(shownGlass()?.querySelectorAll(TAB) ?? [])].map(titleOf);
}

/** The names of the tabs of the part whose settings the panel shows; none for a part of one tab. */
function partTabTitles(): string[] {
  return [...(shownGlass()?.querySelectorAll(`.${PANEL_HEAD} > .${TAB_ROW} .tab`) ?? [])].map(titleOf);
}

/** Every thing the window shows under the keys' cursor where the keys are: in the subwindow open, which alone takes
 * them, what it opened from still showing its own; else anywhere a person sees it (on the glass shown, not one covered by it,
 * and off the glass), by its words or its classes. */
function cursors(): string[] {
  const glass = shownGlass();
  const isSeen = (element: Element) => [null, glass].includes(element.closest<HTMLElement>('.glass'));
  const keys = subwindowUnderKeys() ?? document;
  return [...keys.querySelectorAll(`.${CURSOR}`)].filter(isSeen).map((element) => words(element) ?? element.className);
}

/** The thing holding the web engine's focus, by its classes, where it is anything but the page itself or a text box
 * the person is typing into: the sidebar's filter box while Rust has the keys in it, or the box of a dialog open; none
 * where nothing else does. A box left holding the focus would take the arrows from llamatron. */
export function focused(): string | null {
  const element = document.activeElement;
  if (!element || element === document.body) {
    return null;
  }
  const isFilterTyped =
    element.classList.contains(FILTER) && document.querySelector('.sidebar')?.getAttribute('data-keys-in') === 'Filter';
  const isDialogBox = element.classList.contains('dialog-box') && element.closest(`.${SUBWINDOW}`) !== null;
  if (isFilterTyped || isDialogBox) {
    return null;
  }
  return element.className || element.tagName;
}

/** Everything one stop of a walk through the window reads at once: the regions' boxes, the layout rules broken and
 * those that looked at nothing, the top bar, the tabs drawn without an icon, the buttons silent under the pointer, how the page area is
 * covered, what the glass shows, the titles of its tabs and of the tabs of the part its panel shows, what shows the
 * keys' cursor, and what holds the web engine's focus. */
export function stop(): object {
  return {
    cursors: cursors(),
    focused: focused(),
    regions: regions(),
    layout: brokenRules(),
    idle_rules: idleRules(),
    top_bar: topBar(),
    tabs_without_icon: tabsWithoutIcon(),
    untitled: untitled(),
    covering: covering(),
    shown: shown(),
    tabs: tabTitles(),
    part_tabs: partTabTitles(),
  };
}

/** The buttons under the notes of the pattern shown, in order. */
export function boxButtons(): string[] {
  return [...(shownGlass()?.querySelectorAll(BOX_BUTTON) ?? [])].map((button) => button.textContent);
}
