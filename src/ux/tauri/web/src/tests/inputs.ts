// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
// What the tests do to the page: keys, clicks, drags, letters typed and files dropped, each sent through the same
// listeners a person's reaches, and answered once the page has painted.
import { DROPDOWN, FILTER, GAUGE, GLASS_STACK, LEAVING, SIDEBAR_HEADING, SUBWINDOW, TOGGLE } from '../classNames';
import { lastAnswer, send } from '../bridge';
import { LandingKindValues, type UiDragLook, UiUserInputKinds } from '../generated/descriptions';
import { targetElement } from '../input';
import { CANNOT_LAND, CLIP_PLACE, DRAG_BLOCK, SETTINGS_BOX, boxOfPlace } from '../shell/DragBlock';
import { TILE_CELL, TILE_HEAD } from '../widgets/PartTiles';
import { SHADE, anchorOf } from '../shell/Subwindow';
import { DRAG_FROM, DRAG_ONTO, LANDING_BAR } from '../widgets/dragMarks';
import {
  ACROSS_MARK,
  SCROLL_AREA,
  SCROLL_BLOCK,
  SCROLL_FRAME,
  SCROLL_MARK,
  TAB_FRAME,
  holdsMoreAcross,
  holdsMoreDown,
} from '../widgets/scrolling';
import { placesOf, shownGlass } from '../shell/shownGlass';
import { charactersDrawnAlone, fieldBoxes, pointInCut } from './layoutRules';
import {
  DRAWING,
  boxOf,
  characterMiddle,
  covering,
  cursor,
  drawnNotes,
  drawnStepLines,
  field,
  focused,
  isBarOnEdge,
  isOutlineDrawn,
  middle,
  middleOf,
  named,
  painted,
  settled,
  shown,
  subwindow,
  titled,
} from './reading';

/** Where on a gauge a drag starts, as a share of its width. */
const DRAG_START = 0.1;

/** A double click's count of presses, which the second press's events carry. */
const DOUBLE_CLICK = 2;

/** An event of the pointer at a point: the first press of a click by its main button, unless told otherwise. */
export function pointer(
  type: string,
  element: EventTarget,
  clientX: number,
  clientY: number,
  { detail = 1, button = 0 } = {},
): void {
  const init = { bubbles: true, cancelable: true, pointerId: 1, isPrimary: true, button, buttons: 1, detail };
  element.dispatchEvent(new PointerEvent(type, { ...init, clientX, clientY }));
}

/** Clicks in a row on an element's middle, through the page's one pointer listener, each counting the clicks so far
 * (two a double click), answered and painted: each after the first on what is under the pointer by then, as a person's
 * is, such as what the first opened. */
async function clickTimes(element: HTMLElement, count: number): Promise<void> {
  const [x, y] = middle(element);
  let pressed: Element = element;
  for (let detail = 1; detail <= count; detail += 1) {
    pointer('pointerdown', pressed, x, y, { detail });
    pointer('pointerup', pressed, x, y, { detail });
    await lastAnswer;
    await painted();
    pressed = document.elementFromPoint(x, y) ?? element;
  }
}

/** Clicks in a row on the place a target names, answered and painted. */
export async function clickPlace(target: number, count: number): Promise<object> {
  const element = placesOf(target).at(-1);
  if (!element) {
    return { error: `no place is the target ${target}` };
  }
  await clickTimes(element, count);
  return {};
}

/** A double click on the named thing, through the page's one pointer listener: whether a dialog's box then has the
 * caret. */
export async function doubleClick(text: string): Promise<object> {
  const element = named(text);
  if (!element) {
    return { error: `nothing on the glass is named ${text}` };
  }
  await clickTimes(element, DOUBLE_CLICK);
  return { is_box_focused: document.activeElement?.classList.contains('dialog-box') ?? false };
}

/** A click on the square of the named switch: the field as it then shows. */
export async function clickToggle(label: string): Promise<object> {
  const square = named(label)?.querySelector(`.${TOGGLE}`);
  if (!square) {
    return { error: `no switch is named ${label}` };
  }
  clickOn(square);
  await lastAnswer;
  await painted();
  return field(label);
}

/** A click in the middle of an element, through the page's one pointer listener. */
export function clickOn(element: Element): void {
  pointer('pointerdown', element, ...middle(element));
  pointer('pointerup', element, ...middle(element));
}

/** A click on the named thing, on the glass first or in the sidebar first, answered and painted. */
export async function click(text: string, first: 'glass' | 'sidebar' = 'glass'): Promise<object> {
  const element = named(text, first);
  if (!element) {
    return { error: `nothing on the glass is named ${text}` };
  }
  clickOn(element);
  await lastAnswer;
  await painted();
  return fieldBoxes();
}

/** A click in the corner cut from the tab of a name, on what is drawn there: the name of the tab chosen after it. */
export async function clickTabCorner(text: string): Promise<object> {
  const tab = named(text)?.closest<HTMLElement>('.tab');
  if (!tab) {
    return { error: `no tab is named ${text}` };
  }
  const at = pointInCut(tab);
  const under = document.elementFromPoint(...at) ?? tab;
  pointer('pointerdown', under, ...at);
  pointer('pointerup', under, ...at);
  await lastAnswer;
  await painted();
  return { chosen: shownGlass()?.querySelector('.tab.chosen .tab-title')?.textContent ?? null };
}

/** A drag along the named field's gauge to a share of its width, in moves a frame apart; the value's text after. */
export async function drag(label: string, to: number, moves: number): Promise<object> {
  const gauge = named(label)?.querySelector<HTMLElement>(`.${GAUGE}`);
  if (!gauge) {
    return { error: `no gauge is named ${label}` };
  }
  const box = gauge.getBoundingClientRect();
  const [, y] = middleOf(box);
  const along = (share: number) => box.left + box.width * share;
  pointer('pointerdown', gauge, along(DRAG_START), y);
  for (let move = 1; move <= moves; move += 1) {
    pointer('pointermove', gauge, along(DRAG_START + ((to - DRAG_START) * move) / moves), y);
    await painted();
  }
  pointer('pointerup', gauge, along(to), y);
  await lastAnswer;
  await painted();
  return field(label);
}

/** The press a drag over the glass holds, not yet let go: the element pressed and where the pointer stands. */
let heldDrag: { element: HTMLElement; at: [number, number] } | null = null;

/** A box of Arrange's grid. */
const ARRANGE_BOX = '.arrange-grid > *';
/** A row of a box of settings, or a tile's head; a field that a thing dragged would land on; and the most of the outline
 * of a landing's place that the block may cover, as a share. */
const ROW_OF_BOX = `.field, .${TILE_HEAD}`;
const FIELD_ONTO = `.field.${DRAG_ONTO}`;
const MOST_COVERED = 0.5;

/** Whether one element is drawn as large as another. */
function isAsLargeAs(one: Element, other: Element): boolean {
  const [box, like] = [one.getBoundingClientRect(), other.getBoundingClientRect()];
  return Math.abs(box.width - like.width) < 1 && Math.abs(box.height - like.height) < 1;
}

/** The length two stretches of one line share. */
function shared([from, to]: [number, number], [start, end]: [number, number]): number {
  return Math.max(0, Math.min(to, end) - Math.max(from, start));
}

/** The share of a place's outline that a block covers. */
function coveredOutline(block: Element, place: Element): number {
  const [over, box] = [block.getBoundingClientRect(), place.getBoundingClientRect()];
  const across = shared([over.left, over.right], [box.left, box.right]);
  const down = shared([over.top, over.bottom], [box.top, box.bottom]);
  const rows = [box.top, box.bottom].filter((at) => over.top <= at && at <= over.bottom).length;
  const columns = [box.left, box.right].filter((at) => over.left <= at && at <= over.right).length;
  return (across * rows + down * columns) / (box.width + box.height + box.width + box.height);
}

/** Whether a block names a box of settings by one row of it, or a row of the sidebar's, and leaves more than half of the
 * outline of the place it is over seen. */
function isNameAlone(block: Element, dragged: Element, place: Element): boolean {
  const row = (dragged.querySelector(ROW_OF_BOX) ?? dragged).getBoundingClientRect();
  const { height } = block.getBoundingClientRect();
  return height <= row.height + 1 && coveredOutline(block, place) < MOST_COVERED;
}

/** Whether an element is drawn around a place in the window. */
function isAround(element: Element, [x, y]: [number, number]): boolean {
  const box = element.getBoundingClientRect();
  return x >= box.left && x <= box.right && y >= box.top && y <= box.bottom;
}

/** The named thing pressed and moved over another named thing, as a person drags it, not yet let go: what the window
 * then draws of the drag: the name on the block at the pointer, whether the block is as large as the thing dragged, as
 * a clip where it came from the sidebar, or the name alone of a box of settings or of an item over a field that takes
 * it, and is under the pointer, whether the place it came from is marked, the kind of the move's bar where there is one
 * and whether it is on the edge of the place dragged onto that its kind names, whether a box is outlined as where it
 * would be dropped and whether the place dragged onto is drawn so, its outline seen, and whether the pointer says it
 * cannot land. Each named thing is looked for on the glass first, or in the sidebar first. */
export async function dragOver(from: string, onto: string, first: 'glass' | 'sidebar' = 'glass'): Promise<object> {
  const [start, end] = [named(from, first), named(onto, first)];
  if (!start || !end) {
    return { error: `nothing on the glass is named ${from} or ${onto}` };
  }
  pointer('pointerdown', start, ...middle(start));
  await movePressed(start, middle(end));
  return dragShown(start, end);
}

/** The pressed thing moved to a point, not let go there, answered and painted. */
async function movePressed(element: HTMLElement, at: [number, number]): Promise<void> {
  heldDrag = { element, at };
  pointer('pointermove', element, ...at);
  await painted();
  await lastAnswer;
  await painted();
}

/** What the window draws of the drag under way of one thing, which would land on another. */
function dragShown(start: HTMLElement, end: HTMLElement): object {
  const bar = document.querySelector(`.${LANDING_BAR}`);
  const block = document.querySelector<HTMLElement>(`.${DRAG_BLOCK}`);
  const like = start.closest('.sidebar') ? document.querySelector(CLIP_PLACE) : (start.closest(ARRANGE_BOX) ?? start);
  const isItsSize = (shown: HTMLElement) =>
    start.matches(`${SETTINGS_BOX}, .${TILE_CELL}`) || end.matches(FIELD_ONTO)
      ? isNameAlone(shown, start, end)
      : like !== null && isAsLargeAs(shown, like);
  return {
    name: block?.querySelector('.name')?.textContent ?? null,
    is_its_size: block !== null && isItsSize(block),
    is_at_pointer: block !== null && heldDrag !== null && isAround(block, heldDrag.at),
    is_from_marked: start.classList.contains(DRAG_FROM),
    bar: Object.values(LandingKindValues).find((kind) => bar?.classList.contains(kind)) ?? null,
    is_bar_on_edge: bar !== null && isBarOnEdge(bar, end),
    is_outlined: document.querySelector(`.${DRAG_ONTO}`) !== null,
    is_onto_outlined: isOutlineDrawn(end),
    cannot_land: document.documentElement.hasAttribute(CANNOT_LAND),
  };
}

/** A point of the window beside every place, in pixels: a pressed thing moved there is off its place, so that a drag of
 * it is under way and the window shows the places that only a drag lands on. */
const BESIDE: [number, number] = [1, 1];

/** The innermost place of a target scrolled into view, and its middle, where the page shows it there; none where it
 * shows another thing. */
function reachable(target: number): { place: HTMLElement; at: [number, number] } | null {
  const place = placesOf(target).at(-1);
  place?.scrollIntoView({ block: 'nearest', inline: 'nearest' });
  const at = place ? middle(place) : null;
  return place && at && targetElement(document.elementFromPoint(...at)) === place ? { place, at } : null;
}

/** The place of a target a drag would land on, and how the block on the pointer of that drag looks. */
type Expected = { landing: number; look: UiDragLook };

/** The place a target names pressed and moved over another's, each in its middle on whatever the page shows there and
 * scrolled into view first, as a person drags it with the wheel, not yet let go: what the window then draws of the
 * drag, on the boxes a drag of that look marks. A place that only a drag shows is found by a first drag, called off;
 * the second goes to it in one move, before the page has shown it, and rests there. */
export async function dragPlaces(from: number, onto: number, { landing, look }: Expected): Promise<object> {
  const start = reachable(from);
  if (!start) {
    return { error: `the pointer does not reach the place pressed, ${from}` };
  }
  const isShownBefore = placesOf(onto).length > 0;
  const press = () => {
    pointer('pointerdown', document.elementFromPoint(...start.at) ?? start.place, ...start.at);
  };
  press();
  await movePressed(start.place, BESIDE);
  const over = reachable(onto);
  if (!over) {
    return { error: `the pointer does not reach the place let go on, ${onto}` };
  }
  if (!isShownBefore) {
    pointer('pointercancel', start.place, ...BESIDE);
    press();
  }
  await movePressed(start.place, over.at);
  await lastAnswer;
  await painted();
  return dragShown(boxOfPlace(from, look.kind) ?? start.place, boxOfPlace(landing, look.kind) ?? over.place);
}

/** The drag the last step left held let go where the pointer stands: the scenes' names after. */
export async function letGo(): Promise<object> {
  if (!heldDrag) {
    return { error: 'no drag is held' };
  }
  pointer('pointerup', heldDrag.element, ...heldDrag.at);
  heldDrag = null;
  await lastAnswer;
  await painted();
  const scenes = [...document.querySelectorAll('.scene-header .name')].map((name) => name.textContent);
  return { scenes };
}

/** The glass's drawing pressed on a character, by its line and column, moved to another and let go there, as a person
 * clicks or drags on it, a click where the two are one: the drawing's lines after. */
export async function dragDrawing(from: [number, number], to: [number, number]): Promise<object> {
  const drawing = shownGlass()?.querySelector<HTMLElement>(DRAWING);
  if (!drawing) {
    return { error: 'the glass shows no drawing' };
  }
  const character = (at: [number, number]) => characterMiddle(drawing, at);
  pointer('pointerdown', drawing, ...character(from));
  if (from[0] !== to[0] || from[1] !== to[1]) {
    pointer('pointermove', drawing, ...character(to));
    await painted();
    await lastAnswer;
  }
  pointer('pointerup', drawing, ...character(to));
  await lastAnswer;
  await painted();
  return { lines: drawing.textContent.split('\n'), notes: drawnNotes(drawing), edges: drawnStepLines(drawing) };
}

/** The pointer the web engine shows as the left-and-right resize arrow. */
const RESIZE_ARROW = 'ew-resize';

/** The pointer moved onto the middle of a character of the glass's drawing, by its line and column, pressing nothing:
 * whether the drawing then shows the left-and-right resize arrow, as it does over a drag handle. */
export function pointOver(at: [number, number]): object {
  const drawing = shownGlass()?.querySelector<HTMLElement>(DRAWING);
  if (!drawing) {
    return { error: 'the glass shows no drawing' };
  }
  const [clientX, clientY] = characterMiddle(drawing, at);
  const under = document.elementFromPoint(clientX, clientY) ?? drawing;
  under.dispatchEvent(new PointerEvent('pointermove', { bubbles: true, clientX, clientY }));
  return { is_resize_arrow: getComputedStyle(drawing).cursor === RESIZE_ARROW };
}

/** A click on the first step's cell of the row a label names, in whichever of the glass's drawings draws it, the cell
 * found right of the first line drawn at the left of a step down that row: the subwindow open after, none where none
 * is. */
export async function clickRowCell(label: string): Promise<object> {
  const drawings = [...(shownGlass()?.querySelectorAll<HTMLElement>(DRAWING) ?? [])];
  for (const drawing of drawings) {
    const line = drawing.textContent.split('\n').findIndex((text) => text.includes(label));
    const edges = drawnStepLines(drawing).filter((edge) => edge.top <= line && line <= edge.bottom);
    if (line < 0 || edges.length === 0) {
      continue;
    }
    const column = Math.min(...edges.map((edge) => edge.column)) + 1;
    const [x, y] = characterMiddle(drawing, [line, column]);
    pointer('pointerdown', drawing, x, y);
    pointer('pointerup', drawing, x, y);
    await lastAnswer;
    await painted();
    return { subwindow: subwindow() };
  }
  return { error: `no drawing on the glass draws a row of steps named ${label}` };
}

/** Arrange's grid scrolled to its far corner: how far it went down and across, where the first track's header and
 * the first scene's header stood before and after, and how many cells each of its rows holds, top to bottom. */
export async function scrollGrid(): Promise<object> {
  const grid = shownGlass()?.querySelector<HTMLElement>('.arrange-grid');
  if (!grid) {
    return { error: 'Arrange is not shown' };
  }
  const places = () => ({
    header: boxOf(grid.querySelector('.track-header')),
    scene: boxOf(grid.querySelector('.scene-header')),
  });
  const before = places();
  // The line before the drum tracks lies over the cells, no cell itself.
  const cells = [...grid.children].filter((child) => getComputedStyle(child).position !== 'absolute');
  const rowTops = cells.map((cell) => Math.round(cell.getBoundingClientRect().top));
  const rows = [...new Set(rowTops)].map((top) => rowTops.filter((other) => other === top).length);
  grid.scrollTop = grid.scrollHeight;
  grid.scrollLeft = grid.scrollWidth;
  await painted();
  return { down: grid.scrollTop, across: grid.scrollLeft, before, after: places(), rows };
}

/** The places whose area that scrolls a test clicks the scroll mark of, and where each is found. */
export type UiScrolledPlace = 'TabBox' | 'Dialog' | 'Arrange';

export const SCROLLED_PLACES: Record<UiScrolledPlace, string> = {
  TabBox: `.glass:not(.${LEAVING}) .${TAB_FRAME}`,
  Dialog: `.${SUBWINDOW} .dialog-frame`,
  Arrange: `.glass:not(.${LEAVING}) .arrange-frame`,
};

/** How far along its track a test drags a scroll mark's block, in pixels. */
const BLOCK_DRAG = 10;

/** The scroll mark of the area that scrolls in the place a selector names (the tab box, Help's text, Arrange's grid),
 * its block dragged down its track, or right for the mark across, as a person drags it: whether the area holds more
 * than it shows that way, whether its mark is shown, how far the area stood scrolled before, how far the drag moved the area, how far its block moved, and how
 * far the glass itself scrolled. */
export async function scrollMark(place: string, isAcross: boolean): Promise<object> {
  const glass = shownGlass();
  const frame = document.querySelector(`${place}.${SCROLL_FRAME}, ${place} .${SCROLL_FRAME}`);
  const area = frame?.querySelector<HTMLElement>(`:scope > .${SCROLL_AREA}`);
  if (!glass || !frame || !area) {
    return { error: `no area that scrolls is at ${place}` };
  }
  const isOverflowing = isAcross ? holdsMoreAcross(area) : holdsMoreDown(area);
  const way = isAcross ? `.${ACROSS_MARK}` : `:not(.${ACROSS_MARK})`;
  const track = frame.querySelector<HTMLElement>(`:scope > .${SCROLL_MARK}${way}`);
  const block = track?.querySelector<HTMLElement>(`.${SCROLL_BLOCK}`);
  if (!track || !block || track.getClientRects().length === 0) {
    return { overflows: isOverflowing, is_shown: false, stood_at: 0, moved: 0, block_moved: 0, glass: glass.scrollTop };
  }
  const stoodAt = isAcross ? area.scrollLeft : area.scrollTop;
  // From the area's start: keeping the cursor in view may have scrolled it, even to its end.
  area.scrollTop = 0;
  area.scrollLeft = 0;
  await painted();
  const startOf = () => (isAcross ? area.scrollLeft : area.scrollTop);
  const blockAt = () => (isAcross ? block.getBoundingClientRect().left : block.getBoundingClientRect().top);
  const [before, blockBefore] = [startOf(), blockAt()];
  const [x, y] = middle(block);
  const [toX, toY] = isAcross ? [x + BLOCK_DRAG, y] : [x, y + BLOCK_DRAG];
  pointer('pointerdown', block, x, y);
  pointer('pointermove', block, toX, toY);
  pointer('pointerup', block, toX, toY);
  await painted();
  return {
    overflows: isOverflowing,
    is_shown: true,
    stood_at: stoodAt,
    moved: startOf() - before,
    block_moved: blockAt() - blockBefore,
    glass: glass.scrollTop,
  };
}

/** The llama clicked, which goes back to Arrange, answered and painted: how the page area is covered then. */
export async function back(): Promise<object> {
  const llama = document.querySelector('.llama');
  if (!llama) {
    return { error: 'the llama is not shown' };
  }
  clickOn(llama);
  await lastAnswer;
  await painted();
  await settled();
  return covering();
}

/** The thing named in the sidebar or on the glass opened by a double-click, answered and painted: what the glass then
 * shows. */
export async function open(text: string): Promise<object> {
  const element = named(text, 'sidebar');
  if (!element) {
    return { error: `nothing on the glass or in the sidebar is named ${text}` };
  }
  const [x, y] = middle(element);
  pointer('pointerdown', element, x, y, { detail: DOUBLE_CLICK });
  pointer('pointerup', element, x, y, { detail: DOUBLE_CLICK });
  await lastAnswer;
  await painted();
  await settled();
  return shown();
}

/** A click where nothing is to be clicked, on the sidebar's heading or on the page's own glass, answered and painted:
 * what the cursor is on then. */
export async function clickBlank(isInSidebar: boolean): Promise<object> {
  const blank = isInSidebar ? document.querySelector(`.${SIDEBAR_HEADING}`) : shownGlass();
  if (!blank) {
    return { error: 'no heading or page is shown' };
  }
  clickOn(blank);
  await lastAnswer;
  await painted();
  return cursor();
}

/** The arrow keys, by the web engine's names. */
export const [UP, DOWN, LEFT, RIGHT] = ['ArrowUp', 'ArrowDown', 'ArrowLeft', 'ArrowRight'];

/** A file dropped on the window, sent as the window sends a person's drop, once its answer is applied. */
export async function dropFile(path: string): Promise<null> {
  send({ kind: UiUserInputKinds.Dropped, path });
  await lastAnswer;
  return null;
}

/** The button or icon a person would point at by what it says under the pointer, clicked at its middle, where the glass
 * around an open dialog may be drawn over it: its classes after the answer. */
export async function button(hint: string): Promise<object> {
  const found = titled(hint);
  if (!found) {
    return { error: `no button says ${hint}` };
  }
  clickOn(document.elementFromPoint(...middle(found)) ?? found);
  await lastAnswer;
  await painted();
  return { classes: titled(hint)?.className ?? null };
}

/** How long a person holds the mouse's button down in a click, after the page has answered the press. */
const PRESS_TIME = 80;

/** A row of the sidebar by its words, or the button of one of its lists by what it says under the pointer, pressed as a
 * person presses it: the mouse's button down on its middle, held while the page answers and draws and a moment more,
 * then let go on whatever is drawn under the pointer by then; the page's answer awaited. */
export async function pressInSidebar(text: string): Promise<object> {
  const found = named(text, 'sidebar') ?? titled(text);
  if (!found) {
    return { error: `nothing in the sidebar and no button of its lists says ${text}` };
  }
  const [x, y] = middle(found);
  pointer('pointerdown', found, x, y);
  await lastAnswer;
  await painted();
  await new Promise((held) => setTimeout(held, PRESS_TIME));
  pointer('pointerup', document.elementFromPoint(x, y) ?? found, x, y);
  await lastAnswer;
  await painted();
  return {};
}

/** A click on the glass round a dialog just inside its top left corner, outside the dialog, answered and painted. */
export async function clickShade(): Promise<object> {
  const shade = document.querySelector(`.${SHADE}`);
  if (!shade) {
    return { error: 'no dialog is open' };
  }
  const box = shade.getBoundingClientRect();
  pointer('pointerdown', shade, box.left + 1, box.top + 1);
  pointer('pointerup', shade, box.left + 1, box.top + 1);
  await lastAnswer;
  await painted();
  return {};
}

/** Text typed into the sidebar's filter box a letter at a time, each key sent as a person's is: how many keys the page
 * took from the box, and how many rows the sidebar's list then shows. */
export async function typeFilter(text: string): Promise<object> {
  const box = document.querySelector<HTMLInputElement>(`.sidebar .${FILTER}`);
  if (!box) {
    return { error: 'the sidebar has no filter box' };
  }
  clickOn(box);
  box.focus();
  let taken = 0;
  for (const letter of text) {
    const key = new KeyboardEvent('keydown', { key: letter, code: letter, bubbles: true, cancelable: true });
    if (!box.dispatchEvent(key)) {
      taken += 1;
    }
    box.value += letter;
    box.dispatchEvent(new Event('input', { bubbles: true }));
    await lastAnswer;
  }
  await painted();
  return { taken, longest: box.maxLength, rows: document.querySelectorAll('.sidebar .table-row').length };
}

/** A text typed into the box of the dialog open, in place of its text, as a person selects it all and types; the box's
 * text after, and the kinds of element that join its characters into one sign (rule 37). */
export async function typeBox(text: string): Promise<object> {
  const box = document.querySelector<HTMLInputElement>(`.${SUBWINDOW} .dialog-box`);
  if (!box) {
    return { error: 'no dialog with a box is open' };
  }
  box.focus();
  box.value = text;
  box.dispatchEvent(new Event('input', { bubbles: true }));
  await lastAnswer;
  await painted();
  return { text: box.value, joined: charactersDrawnAlone() };
}

/** The sidebar's filter box's text, all of it selected, the caret in the box. */
export function filterBox(): object {
  const box = document.querySelector<HTMLInputElement>(`.sidebar .${FILTER}`);
  if (!box) {
    return { error: 'the sidebar has no filter box' };
  }
  box.focus();
  box.select();
  return { text: box.value };
}

/** A system's Edit item as the web engine raises it, by its clipboard event, in the sidebar's filter box or on the
 * page: whether the page took the engine's question whether the item is greyed (answering it is not), and whether it
 * took the item chosen. */
export async function systemItem(event: string, isInBox: boolean): Promise<object> {
  const box = document.querySelector<HTMLInputElement>(`.sidebar .${FILTER}`);
  if (!box) {
    return { error: 'the sidebar has no filter box' };
  }
  if (isInBox) {
    box.focus();
  } else {
    box.blur();
  }
  const target = isInBox ? box : document.body;
  const isTaken = (type: string) =>
    !target.dispatchEvent(new ClipboardEvent(type, { bubbles: true, cancelable: true }));
  const isQuestionTaken = isTaken(`before${event}`);
  const isChoiceTaken = isTaken(event);
  await lastAnswer;
  return { is_question_taken: isQuestionTaken, is_choice_taken: isChoiceTaken };
}

/** The pointer moved as a person's is, a pixel at a time from one point to another: at each pixel the element it was
 * over gets a pointerout where the element under it changes, and the element under it a pointermove. */
function movePointer(from: [number, number], to: [number, number]): void {
  const steps = Math.ceil(Math.max(Math.abs(to[0] - from[0]), Math.abs(to[1] - from[1])));
  let over = document.elementFromPoint(...from) ?? document.body;
  for (let step = 1; step <= steps; step += 1) {
    const along = (start: number, end: number) => start + ((end - start) * step) / steps;
    const [clientX, clientY] = [along(from[0], to[0]), along(from[1], to[1])];
    const under = document.elementFromPoint(clientX, clientY) ?? document.body;
    if (under !== over) {
      over.dispatchEvent(new PointerEvent('pointerout', { bubbles: true, relatedTarget: under, clientX, clientY }));
    }
    under.dispatchEvent(new PointerEvent('pointermove', { bubbles: true, clientX, clientY }));
    over = under;
  }
}

/** The pointer moved from the thing the dropdown open opened from, across any gap, onto the dropdown's first row, then
 * off both onto the page's glass, as a person's pointer leaving it: whether the dropdown stood open after the first
 * move, and what stands open after the second. */
export async function pointerLeaves(): Promise<object> {
  const dropdown = document.querySelector<HTMLElement>(`.${DROPDOWN}`);
  const anchor = dropdown?.dataset.anchor ? anchorOf(dropdown.dataset.anchor) : null;
  const row = dropdown?.querySelector('.table-row');
  const elsewhere = document.querySelector(`.${GLASS_STACK}`);
  if (!dropdown || !anchor || !row || !elsewhere) {
    return { error: 'no dropdown is open from a thing on the page' };
  }
  const onRow = middle(row);
  movePointer([onRow[0], middle(anchor)[1]], onRow);
  await lastAnswer;
  await painted();
  const isStayingBetween = subwindow() !== null;
  movePointer(onRow, middle(elsewhere));
  await lastAnswer;
  await painted();
  return { stays_between: isStayingBetween, left: subwindow() };
}

/** Before a key's web name, the words that say Shift or Control is held with it ("Shift+Tab", "Control+z"). */
const SHIFT = 'Shift+';

const CONTROL = 'Control+';

/** A key pressed on the page as a person presses it, by its web name, Shift or Control held where the name says so. */
export function pressKey(name: string, isRepeat = false): void {
  const isShift = name.startsWith(SHIFT);
  const isControl = name.startsWith(CONTROL);
  const key = isShift ? name.slice(SHIFT.length) : isControl ? name.slice(CONTROL.length) : name;
  const init = {
    key,
    code: key,
    shiftKey: isShift,
    ctrlKey: isControl,
    repeat: isRepeat,
    bubbles: true,
    cancelable: true,
  };
  document.body.dispatchEvent(new KeyboardEvent('keydown', init));
}

/** An arrow pressed on the page as one held down and answered, the cursor staying at the page's edge: held, it never
 * crosses to the sidebar (1454 A); Up past the page's top gives the keys to the line over the page, and Down brings
 * them back. */
export async function stepOnPage(key: string): Promise<void> {
  pressKey(key, true);
  await lastAnswer;
  if (cursor().context_bar === null) {
    return;
  }
  pressKey(DOWN);
  await lastAnswer;
}

/** Keys pressed in turn, untimed, each answered before the next, the last one's change painted. */
export async function pressAll(keys: string[]): Promise<object> {
  for (const key of keys) {
    pressKey(key);
    await lastAnswer;
  }
  await painted();
  return {};
}

/** An arrow pressed until the cursor stops moving, each press answered before the next: what the cursor was on after
 * each press that moved it, in order, and what held the web engine's focus after any press. No frame is waited for: an
 * answer applied has drawn the page and scrolled the cursor into view, and each reading lays the page out. */
export async function pressUntilStopped(key: string): Promise<object> {
  const read = () => {
    const { text, arrange_cell } = cursor();
    return { text, arrange_cell };
  };
  const stops = [];
  const holders: string[] = [];
  let before = read();
  for (;;) {
    pressKey(key);
    await lastAnswer;
    await settled();
    holders.push(...[focused()].filter((holder) => holder !== null));
    const after = read();
    if (JSON.stringify(after) === JSON.stringify(before)) {
      return { stops, holders };
    }
    stops.push(after);
    before = after;
  }
}
