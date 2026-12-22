// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
// The test door's half in the page: runs each step it is sent through the same listeners a person's key or pointer
// reaches, times a key from its press to the frame that shows its change, and reads what is shown for the layout
// rules.
import { WINDOW_ID } from '../apply';
import { onDoorStep } from '../bridge';
import type { Role } from '../generated/descriptions';
import { LandingKindValues, RoleValues, UiUserInputKinds } from '../generated/descriptions';
import { lastAnswer, send, targetElement } from '../input';
import { bootReport, letBootEnd, stopBootAt } from '../shell/Boot';
import { CANNOT_LAND, DRAG_LABEL } from '../shell/DragLabel';
import { UNSEEN_TAB, anchorBox, anchorOf } from '../shell/Subwindow';
import { cellDots, roleClass } from '../widgets/Drawing';
import { ACROSS, DRAG_FROM, DRAG_ONTO, LANDING_BAR } from '../widgets/dragMarks';
import { characterSize } from '../widgets/room';
import {
  ACROSS_MARK,
  COLUMN_ROW,
  SCROLL_AREA,
  SCROLL_BLOCK,
  SCROLL_FRAME,
  SCROLL_MARK,
  TAB_FRAME,
} from '../widgets/scrolling';
import {
  CUT,
  HALF,
  brokenRules,
  charactersDrawnAlone,
  cursorValueReads,
  dialogTabsWhole,
  fieldBoxes,
  isInside,
  shownGlass,
  textsUnderChevrons,
} from './layout_rules';

/** Every step's name, as the test sends it. */
const STEP = {
  Ready: 'Ready',
  Stop: 'Stop',
  Press: 'Press',
  Keys: 'Keys',
  KeyUntilStopped: 'KeyUntilStopped',
  Click: 'Click',
  ClickRow: 'ClickRow',
  ClickPlace: 'ClickPlace',
  Drag: 'Drag',
  DragOver: 'DragOver',
  DragRowOver: 'DragRowOver',
  LetGo: 'LetGo',
  DragDrawing: 'DragDrawing',
  ClickRowCell: 'ClickRowCell',
  Boxes: 'Boxes',
  Cursor: 'Cursor',
  ScrollGrid: 'ScrollGrid',
  ScrollMark: 'ScrollMark',
  Names: 'Names',
  Pluses: 'Pluses',
  Gaps: 'Gaps',
  Sections: 'Sections',
  TopBar: 'TopBar',
  Button: 'Button',
  PressInSidebar: 'PressInSidebar',
  TypeFilter: 'TypeFilter',
  Subwindow: 'Subwindow',
  ClickShade: 'ClickShade',
  PointerLeaves: 'PointerLeaves',
  Dropdowns: 'Dropdowns',
  Arrows: 'Arrows',
  TabEnds: 'TabEnds',
  FilterBox: 'FilterBox',
  SystemItem: 'SystemItem',
  Back: 'Back',
  Columns: 'Columns',
  Open: 'Open',
  Sidebar: 'Sidebar',
  ClickBlank: 'ClickBlank',
  Reach: 'Reach',
  Boot: 'Boot',
  BootAt: 'BootAt',
  BootEnd: 'BootEnd',
  TypeBox: 'TypeBox',
  Field: 'Field',
  DoubleClick: 'DoubleClick',
  ClickToggle: 'ClickToggle',
  GlassType: 'GlassType',
  DropFile: 'DropFile',
  PointOver: 'PointOver',
} as const;

type DoorStep =
  | { step: typeof STEP.Ready }
  | { step: typeof STEP.Stop }
  | { step: typeof STEP.Press; keys: string[]; count: number }
  | { step: typeof STEP.Keys; keys: string[] }
  | { step: typeof STEP.KeyUntilStopped; key: string }
  | { step: typeof STEP.Click; text: string }
  | { step: typeof STEP.ClickRow; text: string }
  | { step: typeof STEP.ClickPlace; target: number; count: number }
  | { step: typeof STEP.Drag; label: string; to: number; moves: number }
  | { step: typeof STEP.DragOver; from: string; onto: string }
  | { step: typeof STEP.DragRowOver; from: string; onto: string }
  | { step: typeof STEP.LetGo }
  | { step: typeof STEP.DragDrawing; from: [number, number]; to: [number, number] }
  | { step: typeof STEP.PointOver; at: [number, number] }
  | { step: typeof STEP.ClickRowCell; label: string }
  | { step: typeof STEP.Boxes }
  | { step: typeof STEP.Cursor }
  | { step: typeof STEP.ScrollGrid }
  | { step: typeof STEP.ScrollMark; place: UiScrolledPlace; across: boolean }
  | { step: typeof STEP.Names }
  | { step: typeof STEP.Pluses }
  | { step: typeof STEP.Gaps }
  | { step: typeof STEP.Sections }
  | { step: typeof STEP.TopBar }
  | { step: typeof STEP.Button; hint: string }
  | { step: typeof STEP.PressInSidebar; text: string }
  | { step: typeof STEP.TypeFilter; text: string }
  | { step: typeof STEP.Subwindow }
  | { step: typeof STEP.ClickShade }
  | { step: typeof STEP.PointerLeaves }
  | { step: typeof STEP.Dropdowns }
  | { step: typeof STEP.Arrows }
  | { step: typeof STEP.TabEnds; chevrons: number }
  | { step: typeof STEP.FilterBox }
  | { step: typeof STEP.SystemItem; event: string; in_box: boolean }
  | { step: typeof STEP.Back }
  | { step: typeof STEP.Columns; chevrons: number }
  | { step: typeof STEP.Open; text: string }
  | { step: typeof STEP.Sidebar }
  | { step: typeof STEP.ClickBlank; in_sidebar: boolean }
  | { step: typeof STEP.Reach }
  | { step: typeof STEP.Boot }
  | { step: typeof STEP.BootAt; time: number }
  | { step: typeof STEP.BootEnd }
  | { step: typeof STEP.TypeBox; text: string }
  | { step: typeof STEP.Field; label: string }
  | { step: typeof STEP.DoubleClick; text: string }
  | { step: typeof STEP.ClickToggle; label: string }
  | { step: typeof STEP.GlassType }
  | { step: typeof STEP.DropFile; path: string };

/** The steps that read the boot as it plays, never waiting for it, as the slides are waited for. */
const BOOT_STEPS: string[] = [STEP.Boot, STEP.BootAt, STEP.BootEnd, STEP.Press, STEP.Keys];

/** Where on a gauge a drag starts, as a share of its width. */
const DRAG_START = 0.1;
/** A double click's count of presses, which the second press's events carry. */
const DOUBLE_CLICK = 2;

/** The page's regions, by the names the door reports them under; the glass the person sees is reported beside them. */
const REGIONS = {
  top_bar: '.top-bar',
  sidebar: '.sidebar',
  page: '.page-frame',
  stripe: '.stripe',
  glass_stack: '.glass-stack',
  sidebar_list: '.sidebar-list',
};
/** How far apart, in the page's pixels, two edges may stand and be one edge: below a device pixel's rounding. */
const EDGE_GRAIN = 0.5;
/** The engine's clock has a grain of a whole millisecond, so two callbacks of one frame may read this far apart. */
const SAME_FRAME = 4;
/** The longest wait before a press, so that presses arrive at every phase of the screen's refresh as a person's do. */
const FRAME = 16;
const NINETY_FIFTH = 0.95;
/** The words a thing on the page is pointed at by: a tab's title, a field's label, a table's cell or a name. */
const WORDS = '.tab-title, .label, .cell, .name';
/** The style of an outline drawn as a solid line, and the overflow of a box that cuts off nothing. */
const OUTLINE_SOLID = 'solid';
const OVERFLOW_SHOWN = 'visible';

type Box = { left: number; top: number; width: number; height: number };

function boxOf(element: Element | null | undefined): Box | null {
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

/** Every frame's start while a run lasts, to tell whether a frame went by between a key and its paint. */
const frameStarts: number[] = [];
let isWatching = false;

function watchFrames(isOn: boolean): void {
  isWatching = isOn;
  frameStarts.length = 0;
  const each = () => {
    if (!isWatching) {
      return;
    }
    frameStarts.push(performance.now());
    requestAnimationFrame(each);
  };
  if (isOn) {
    requestAnimationFrame(each);
  }
}

/** The next frame: when its callback ran, before style, layout and paint, and when a message posted from it ran,
 * after them. */
function painted(): Promise<{ frame: number; end: number }> {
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

function spread(values: number[]): object {
  const sorted = [...values].sort((a, b) => a - b);
  const at = (share: number) => sorted[Math.max(0, Math.ceil(sorted.length * share) - 1)];
  return { median: at(HALF), p95: at(NINETY_FIFTH), slowest: sorted[sorted.length - 1] };
}

/** What the window draws, marks such as the cursor's included. */
const shownText = () => document.getElementById(WINDOW_ID)?.innerHTML ?? '';

/** The words of a thing on the page. */
function words(element: Element | null | undefined): string | null {
  return element?.querySelector(WORDS)?.textContent ?? null;
}

/** The thing a person would point at by its words, in an open dropdown, which stands over everything, then on the
 * glass they see, then in the sidebar; or in the sidebar before the glass, where it is asked. */
function named(text: string, first: 'glass' | 'sidebar' = 'glass'): HTMLElement | undefined {
  const glass = shownGlass();
  const sidebar = document.querySelector('.sidebar');
  const dropdown = document.querySelector('.dropdown');
  const regions = [dropdown, ...(first === 'sidebar' ? [sidebar, glass] : [glass, sidebar])];
  const targets = regions.flatMap((region) => [...(region?.querySelectorAll<HTMLElement>('[data-target]') ?? [])]);
  return targets.find((element) => words(element) === text);
}

function pointer(type: string, element: EventTarget, clientX: number, clientY: number, detail = 1): void {
  const init = { bubbles: true, cancelable: true, pointerId: 1, isPrimary: true, button: 0, buttons: 1, detail };
  element.dispatchEvent(new PointerEvent(type, { ...init, clientX, clientY }));
}

/** Clicks in a row on an element's middle, through the page's one pointer listener, each counting the clicks so far
 * (two a double click). */
function clickTimes(element: HTMLElement, count: number): void {
  const [x, y] = middle(element);
  for (let detail = 1; detail <= count; detail += 1) {
    pointer('pointerdown', element, x, y, detail);
    pointer('pointerup', element, x, y, detail);
  }
}

/** Clicks in a row on the place a target names, answered and painted. */
async function clickPlace(target: number, count: number): Promise<object> {
  const element = document.querySelector<HTMLElement>(`[data-target="${target}"]`);
  if (!element) {
    return { error: `no place is the target ${target}` };
  }
  clickTimes(element, count);
  await lastAnswer;
  await painted();
  return {};
}

/** A double click on the named thing, through the page's one pointer listener: whether a dialog's box then has the
 * caret. */
async function doubleClick(text: string): Promise<object> {
  const element = named(text);
  if (!element) {
    return { error: `nothing on the glass is named ${text}` };
  }
  clickTimes(element, DOUBLE_CLICK);
  await lastAnswer;
  await painted();
  return { is_box_focused: document.activeElement?.classList.contains('dialog-box') ?? false };
}

/** A click on the square of the named switch: the field as it then shows. */
async function clickToggle(label: string): Promise<object> {
  const square = named(label)?.querySelector('.toggle');
  if (!square) {
    return { error: `no switch is named ${label}` };
  }
  clickOn(square);
  await lastAnswer;
  await painted();
  return field(label);
}

/** The size of the shown glass's type, in pixels, and the layout rules it breaks. */
function glassType(): object {
  const glass = shownGlass();
  return { size: glass ? Number.parseFloat(getComputedStyle(glass).fontSize) : 0, layout: brokenRules() };
}

/** A click in the middle of an element, through the page's one pointer listener. */
function clickOn(element: Element): void {
  pointer('pointerdown', element, ...middle(element));
  pointer('pointerup', element, ...middle(element));
}

/** A click on the named thing, on the glass first or in the sidebar first, answered and painted. */
async function click(text: string, first: 'glass' | 'sidebar' = 'glass'): Promise<object> {
  const element = named(text, first);
  if (!element) {
    return { error: `nothing on the glass is named ${text}` };
  }
  clickOn(element);
  await lastAnswer;
  await painted();
  return fieldBoxes();
}

/** A drag along the named field's gauge to a share of its width, in moves a frame apart; the value's text after. */
async function drag(label: string, to: number, moves: number): Promise<object> {
  const gauge = named(label)?.querySelector<HTMLElement>('.gauge');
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

/** The named thing pressed and moved over another named thing, as a person drags it, not yet let go: what the window
 * then draws of the drag: the label's words, whether the place it came from is marked, the kind of the move's bar
 * where one stands and whether it stands on the edge of the place dragged onto that its kind names, whether a box is
 * outlined as where it would be dropped and whether the place dragged onto is drawn so, its outline seen, and whether
 * the pointer says it cannot land. Each named thing is looked for on the glass first, or in the sidebar first. */
async function dragOver(from: string, onto: string, first: 'glass' | 'sidebar' = 'glass'): Promise<object> {
  const [start, end] = [named(from, first), named(onto, first)];
  if (!start || !end) {
    return { error: `nothing on the glass is named ${from} or ${onto}` };
  }
  heldDrag = { element: start, at: middle(end) };
  pointer('pointerdown', start, ...middle(start));
  pointer('pointermove', start, ...heldDrag.at);
  await painted();
  await lastAnswer;
  await painted();
  const bar = document.querySelector(`.${LANDING_BAR}`);
  return {
    label: document.querySelector(`.${DRAG_LABEL}`)?.textContent ?? null,
    is_from_marked: start.classList.contains(DRAG_FROM),
    bar: Object.values(LandingKindValues).find((kind) => bar?.classList.contains(kind)) ?? null,
    is_bar_on_edge: bar !== null && isBarOnEdge(bar, end),
    is_outlined: document.querySelector(`.${DRAG_ONTO}`) !== null,
    is_onto_outlined: isOutlineDrawn(end),
    cannot_land: document.documentElement.hasAttribute(CANNOT_LAND),
  };
}

/** Whether a place is marked as where a drag would be dropped and its outline is drawn: a solid line of some width,
 * standing whole inside every box around the place that cuts off what overflows it. */
function isOutlineDrawn(place: HTMLElement): boolean {
  const style = getComputedStyle(place);
  const width = Number.parseFloat(style.outlineWidth);
  const isSolid = style.outlineStyle === OUTLINE_SOLID && width > 0;
  const reach = width + Number.parseFloat(style.outlineOffset);
  const box = place.getBoundingClientRect();
  const isInside = (around: Element) => {
    const room = around.getBoundingClientRect();
    return (
      box.left - reach >= room.left &&
      box.right + reach <= room.right &&
      box.top - reach >= room.top &&
      box.bottom + reach <= room.bottom
    );
  };
  const cutting: Element[] = [];
  for (let around = place.parentElement; around; around = around.parentElement) {
    if (getComputedStyle(around).overflow !== OVERFLOW_SHOWN) {
      cutting.push(around);
    }
  }
  return place.classList.contains(DRAG_ONTO) && isSolid && cutting.every(isInside);
}

/** Whether a move's bar stands on the edge of the place dragged onto that its kind names, after it or before it: its
 * middle nearer that edge than half the place's size, by the place's height for a bar across a row, by its width for
 * a bar down a column. */
function isBarOnEdge(bar: Element, onto: HTMLElement): boolean {
  const [line, place] = [bar.getBoundingClientRect(), onto.getBoundingClientRect()];
  const [middle, start, size] = bar.classList.contains(ACROSS)
    ? [line.top + line.height * HALF, place.top, place.height]
    : [line.left + line.width * HALF, place.left, place.width];
  const edge = bar.classList.contains(LandingKindValues.After) ? start + size : start;
  return Math.abs(middle - edge) < size * HALF;
}

/** The drag the last step left held let go where the pointer stands: the scenes' names after. */
async function letGo(): Promise<object> {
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
async function dragDrawing(from: [number, number], to: [number, number]): Promise<object> {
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

/** A drawing on the glass that takes the pointer. */
const DRAWING = '.character-grid[data-target]';

/** The pointer the web engine shows as the left-and-right resize arrow. */
const RESIZE_ARROW = 'ew-resize';

/** The pointer moved onto the middle of a character of the glass's drawing, by its line and column, pressing nothing:
 * whether the drawing then shows the left-and-right resize arrow, as it does over a drag handle. */
function pointOver(at: [number, number]): object {
  const drawing = shownGlass()?.querySelector<HTMLElement>(DRAWING);
  if (!drawing) {
    return { error: 'the glass shows no drawing' };
  }
  const [clientX, clientY] = characterMiddle(drawing, at);
  const under = document.elementFromPoint(clientX, clientY) ?? drawing;
  under.dispatchEvent(new PointerEvent('pointermove', { bubbles: true, clientX, clientY }));
  return { is_resize_arrow: getComputedStyle(drawing).cursor === RESIZE_ARROW };
}

/** The middle of a character of a drawing, by its line and column, where a click on it lands. */
function characterMiddle(drawing: HTMLElement, [line, column]: [number, number]): [number, number] {
  const [box, cell, style] = [drawing.getBoundingClientRect(), characterSize(drawing), getComputedStyle(drawing)];
  const left = box.left + Number.parseFloat(style.paddingLeft) - drawing.scrollLeft + column * cell.width;
  const top = box.top + Number.parseFloat(style.paddingTop) - drawing.scrollTop + line * cell.height;
  return middleOf({ left, top, width: cell.width, height: cell.height });
}

/** A click on the first step's cell of the row a label names, in whichever of the glass's drawings draws it, the cell
 * found right of the first line drawn at the left of a step down that row: the subwindow open after, none where none
 * is. */
async function clickRowCell(label: string): Promise<object> {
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

/** The roles of the lines a drawing draws down at the left of its steps. */
const STEP_LINE_ROLES: Role[] = [RoleValues.StepLine, RoleValues.BeatLine, RoleValues.GroupLine, RoleValues.BarLine];

/** The lines a drawing draws at the left of its steps, each by the column it runs through and the lines of text it
 * runs down from and to. */
function drawnStepLines(drawing: HTMLElement): { column: number; top: number; bottom: number }[] {
  const dots = cellDots();
  const selector = STEP_LINE_ROLES.map((role) => `.${roleClass(role)}`).join(', ');
  const lines = drawing.querySelectorAll<SVGLineElement>(selector);
  return [...lines].map((line) => {
    const [x, from, to] = ['x1', 'y1', 'y2'].map((name) => Number(line.getAttribute(name)));
    const lineAt = (y: number) => Math.floor(y / dots.down);
    return { column: Math.floor(x / dots.across), top: lineAt(from), bottom: lineAt(to) };
  });
}

/** The notes a drawing draws as boxes, each by its line and the columns it reaches from and to. */
function drawnNotes(drawing: HTMLElement): { line: number; left: number; right: number }[] {
  const dots = cellDots();
  const boxes = drawing.querySelectorAll<SVGRectElement>(`.${roleClass(RoleValues.Note)}`);
  return [...boxes].map((box) => {
    const [x, y, width] = ['x', 'y', 'width'].map((name) => Number(box.getAttribute(name)));
    return { line: Math.floor(y / dots.down), left: x / dots.across, right: (x + width) / dots.across };
  });
}

/** Once every slide on the page has ended, so that what is pointed at or measured stands where it stays; a light's
 * blinking never ends and is not waited for. Presses never wait for it, as a person's never do. Each slide is taken
 * to its end at once, where it stands as when its time runs out, so that the tests wait no slide's time. */
async function settled(): Promise<void> {
  const slides = document
    .getAnimations()
    .filter((animation) => animation.effect?.getComputedTiming().iterations !== Infinity);
  for (const slide of slides) {
    slide.finish();
  }
  await Promise.all(slides.map((animation) => animation.finished));
}

/** A field on the glass by its label: the value it shows, whether a switch's square is on, and whether the info bar
 * shows a refusal. */
function field(label: string): object {
  const rows = [...(shownGlass()?.querySelectorAll('.field') ?? [])];
  const row = rows.find((each) => each.querySelector('.label')?.textContent === label);
  return {
    value: row?.querySelector('.value')?.textContent ?? null,
    is_on: Boolean(row?.querySelector('.toggle.on')),
    is_refused: document.querySelector('.status.refusal') !== null,
  };
}

/** The words of whatever the cursor is on, on the glass (else of the box of Arrange it stands in, as a half of a track's
 * header does) and in the sidebar, whether the glass's is in view inside the
 * area it scrolls in, where it stands in one, and the sidebar's inside the area its list scrolls in, and what the mode
 * icon under the icons' cursor says under the pointer, where the keys are on the icons; whether the keys are on the
 * group's name, and whether the filter box has the caret. */
function cursor(): { text: string | null; arrange_cell: object | null; [part: string]: unknown } {
  const row = document.querySelector('.sidebar-list .cursor');
  const area = row?.closest(`.${SCROLL_AREA}`);
  const isInView = row && area ? isInside(row.getBoundingClientRect(), area.getBoundingClientRect()) : false;
  const mode = document.querySelector<HTMLElement>('.modes .cursor')?.title ?? null;
  const grid = shownGlass()?.querySelector<HTMLElement>('.arrange-grid');
  const cell = grid?.querySelector<HTMLElement>('.cursor');
  const shown = shownGlass()?.querySelector('.cursor');
  const shownArea = shown?.closest(`.${SCROLL_AREA}`);
  return {
    text: words(shown) ?? words(shown?.closest(ARRANGE_PLACES)),
    is_in_view: shown && shownArea ? isInside(shown.getBoundingClientRect(), shownArea.getBoundingClientRect()) : true,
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
    mode,
    is_in_box: document.activeElement?.classList.contains('filter') ?? false,
    top_bar: topBarCursor(),
    foot: document.querySelector<HTMLElement>('.sidebar-foot .cursor')?.dataset.action ?? null,
  };
}

/** The titles of the tabs drawn without an icon. */
function tabsWithoutIcon(): string[] {
  const tabs = shownGlass()?.querySelectorAll<HTMLElement>('.tabs .tab') ?? [];
  return [...tabs].filter((tab) => !tab.querySelector('.icon')).map((tab) => tab.textContent);
}

/** Arrange's grid scrolled to its far corner: how far it went down and across, where the first track's header and
 * the first scene's header stood before and after, and how many cells each of its rows holds, top to bottom. */
async function scrollGrid(): Promise<object> {
  const grid = shownGlass()?.querySelector<HTMLElement>('.arrange-grid');
  if (!grid) {
    return { error: 'Arrange is not shown' };
  }
  const places = () => ({
    header: boxOf(grid.querySelector('.track-header')),
    scene: boxOf(grid.querySelector('.scene-header')),
  });
  const before = places();
  const rowTops = [...grid.children].map((cell) => Math.round(cell.getBoundingClientRect().top));
  const rows = [...new Set(rowTops)].map((top) => rowTops.filter((other) => other === top).length);
  grid.scrollTop = grid.scrollHeight;
  grid.scrollLeft = grid.scrollWidth;
  await painted();
  return { down: grid.scrollTop, across: grid.scrollLeft, before, after: places(), rows };
}

/** The places whose area that scrolls a test clicks the scroll mark of, and where each is found. */
type UiScrolledPlace = 'TabBox' | 'Dialog' | 'Arrange';
const SCROLLED_PLACES: Record<UiScrolledPlace, string> = {
  TabBox: `.glass:not(.leaving) .${TAB_FRAME}`,
  Dialog: '.subwindow .dialog-frame',
  Arrange: '.glass:not(.leaving) .arrange-frame',
};

/** How far along its track a test drags a scroll mark's block, in pixels. */
const BLOCK_DRAG = 10;

/** The scroll mark of the area that scrolls in the place a selector names (the tab box, Help's text, Arrange's grid),
 * its block dragged down its track, or right for the mark across, as a person drags it: whether the area holds more
 * than it shows that way, whether its mark is shown, how far the area stood scrolled before, how far the drag moved the area, how far its block moved, and how
 * far the glass itself scrolled. */
async function scrollMark(place: string, isAcross: boolean): Promise<object> {
  const glass = shownGlass();
  const frame = document.querySelector(`${place}.${SCROLL_FRAME}, ${place} .${SCROLL_FRAME}`);
  const area = frame?.querySelector<HTMLElement>(`:scope > .${SCROLL_AREA}`);
  if (!glass || !frame || !area) {
    return { error: `no area that scrolls is at ${place}` };
  }
  const isOverflowing = isAcross ? area.scrollWidth > area.clientWidth + 1 : area.scrollHeight > area.clientHeight + 1;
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

/** Whether an element shows at its middle, nothing drawn over it there. */
function showsAtItsMiddle(element: Element, area: DOMRect): boolean {
  const [x, y] = middle(element);
  const isInArea = x > area.left && x < area.right && y > area.top && y < area.bottom;
  const onTop = isInArea ? document.elementFromPoint(x, y) : null;
  return onTop !== null && element.contains(onTop);
}

/** The top bar's Back to Arrange where it applies; none where it is greyed, on Arrange. */
function backToArrange(): HTMLElement | null {
  return document.querySelector<HTMLElement>(".top-bar [data-action='BackToArrange']:not(.greyed)");
}

/** How the page area is covered: whether the glass the person sees lies whole inside it, how far the area or that
 * glass is scrolled, how many of Arrange's headers and cells show, the stripe's color, the shown page's part of the
 * path, and Back to Arrange's words under the pointer, empty where it is greyed. */
function covering(): object {
  const stack = document.querySelector<HTMLElement>('.glass-stack');
  const glass = shownGlass();
  if (!stack || !glass) {
    return { error: 'the glass is not shown' };
  }
  const area = stack.getBoundingClientRect();
  const arrange = [...document.querySelectorAll('.arrange-grid [data-target]')];
  return {
    is_inside: isInside(glass.getBoundingClientRect(), area),
    scrolled: stack.scrollLeft + stack.scrollTop + glass.scrollLeft + glass.scrollTop,
    arrange_shown: arrange.filter((element) => showsAtItsMiddle(element, area)).length,
    stripe: document.querySelector('.stripe')?.getAttribute('data-page-color') ?? '',
    caption: shownPart(),
    back: backToArrange()?.title ?? '',
  };
}

/** The words of the shown page's part of the path, a space apart; empty on Arrange, whose part stands alone. */
function shownPart(): string {
  const parts = [...document.querySelectorAll('.page-caption .path-part')];
  const shown = parts.length > 1 ? parts[parts.length - 1] : null;
  return [...(shown?.children ?? [])].map((words) => words.textContent).join(' ');
}

/** Back to Arrange clicked, answered and painted: how the page area is covered then. */
async function back(): Promise<object> {
  const button = backToArrange();
  if (!button) {
    return { error: 'Back to Arrange does not apply' };
  }
  clickOn(button);
  await lastAnswer;
  await painted();
  await settled();
  return covering();
}

/** The glass's rows of columns, a dialog's where one is open, after a chevron at one end of each that has one is
 * clicked a number of times (after, or before where the number is less than nothing): each column's name, whether it is
 * shown and whether it lies whole inside the glass and its row, whether each end has columns past it, and the texts a
 * chevron stands over. */
async function columns(chevrons: number): Promise<object> {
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

/** What names a column: its heading or first label, or a table's part's first row's first cell. */
const COLUMN_NAME = '.column-heading, .label, .table-row:not(.heading) .cell';

/** Every button and icon outside the glass that does something when clicked, by its words or its classes, that says
 * nothing under the pointer, a text box not one; then every bar's button that shows no word beside its icon. */
function untitled(): string[] {
  // The path's names are words on a strip of glass, as the sidebar's rows are, which say what they are.
  const glassy = '.glass, .sidebar-glass, .clock, .page-caption';
  const clickable = [...document.querySelectorAll<HTMLElement>('[data-action], [data-target]')];
  const silent = clickable
    .filter((element) => !element.closest(glassy) && !(element instanceof HTMLInputElement) && !element.title)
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

/** The thing named in the sidebar or on the glass opened by a double-click, answered and painted: what the glass then
 * shows. */
async function open(text: string): Promise<object> {
  const element = named(text, 'sidebar');
  if (!element) {
    return { error: `nothing on the glass or in the sidebar is named ${text}` };
  }
  const init = {
    bubbles: true,
    cancelable: true,
    pointerId: 1,
    isPrimary: true,
    button: 0,
    buttons: 1,
    detail: DOUBLE_CLICK,
  };
  const [x, y] = middle(element);
  element.dispatchEvent(new PointerEvent('pointerdown', { ...init, clientX: x, clientY: y }));
  element.dispatchEvent(new PointerEvent('pointerup', { ...init, clientX: x, clientY: y }));
  await lastAnswer;
  await painted();
  await settled();
  return shown();
}

/** What the glass shows: every word on it, the tab chosen, the labels of its fields and table rows, and
 * whether the cursor's row and the first line it opens lie inside the tab box. */
function shown(): object {
  const glass = shownGlass();
  const tabBox = glass?.querySelector('.tab-frame')?.getBoundingClientRect();
  const cursorRow = glass?.querySelector('.tab-frame .cursor');
  const cursor = cursorRow?.getBoundingClientRect();
  // What the cursor's row opens, such as a draw section's lines, shows its first line under it.
  const opened = cursorRow?.nextElementSibling?.matches('.character-grid') ? cursorRow.nextElementSibling : null;
  const isOpenedSeen =
    !opened || !cursor || !tabBox || opened.getBoundingClientRect().top + cursor.height <= tabBox.bottom;
  return {
    is_cursor_seen: !cursor || !tabBox || (isInside(cursor, tabBox) && isOpenedSeen),
    text: glass ? pageText(glass) : '',
    chosen: glass?.querySelector('.tabs .tab.chosen .tab-title')?.textContent ?? null,
    labels: [...(glass?.querySelectorAll('.label') ?? [])].map((label) => label.textContent),
  };
}

/** A click where nothing is to be clicked, on the sidebar's heading or on the page's caption, answered and painted:
 * what the cursor is on then. */
async function clickBlank(isInSidebar: boolean): Promise<object> {
  const words = document.querySelector(isInSidebar ? '.sidebar-heading' : '.page-caption');
  if (!words) {
    return { error: 'no heading or caption is shown' };
  }
  clickOn(words);
  await lastAnswer;
  await painted();
  return cursor();
}

/** The arrow keys, by the web engine's names. */
const [UP, DOWN, LEFT, RIGHT] = ['ArrowUp', 'ArrowDown', 'ArrowLeft', 'ArrowRight'];
/** The most presses of one arrow before a walk gives up, past any row or line a page holds. */
const LONGEST_WALK = 400;
/** The place of the target in where the cursor stands, after the tab. */
const TARGET_PART = 1;

/** Where the glass's cursor stands: the tab shown, then the target of what it is on; in a drawing, which
 * is one target however its own cursor moves, also where its own cursor stands in what it shows. */
function cursorAt(): string {
  const glass = shownGlass();
  const title = (selector: string) => glass?.querySelector(selector)?.textContent ?? '';
  const target = glass?.querySelector('.cursor')?.closest('[data-target]')?.getAttribute('data-target') ?? '';
  return [title('.tabs .tab.chosen .tab-title'), target + drawingCursor()].join('|');
}

/** Where a drawing's own cursor stands, by the text before it, or by the dots of its outline where it is drawn as one,
 * and the text the drawing shows, which changes as it scrolls; none where the cursor is in no drawing. */
function drawingCursor(): string {
  const drawing = shownGlass()?.querySelector('.character-grid.cursor');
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
async function reach(): Promise<object> {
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
  // Away from a place to the end and back again until there, so that a column met along a row is walked too.
  const awayAndBack = async (from: string, away: string, back: string): Promise<boolean> => {
    let at = (await toEnd(away, from)).pop() ?? from;
    for (let count = 0; at !== from && count < LONGEST_WALK; count += 1) {
      const next = await step(back);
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
  let at = line[line.length - 1];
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
      if (index === 0 && !(await rowOver(rowEnd))) {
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
  return shownGlass()?.querySelector('.cursor')?.classList.contains('tab') ?? false;
}

/** The top bar's things shown, from left to right after the sidebar's mode keys, each by its name (the set's file name,
 * a button's or a part of the song's button's action, the clock) with its box; one that has left the bar as the window
 * narrowed is not shown. */
function topBar(): object[] {
  const things = [...document.querySelectorAll<HTMLElement>('.top-bar :is(.set-name, [data-action], .clock)')];
  // A thing without an action by its own class alone, not a mark such as the cursor that it carries for a while.
  const name = (thing: HTMLElement) => thing.dataset.action ?? thing.classList[0];
  const shown = things.filter((thing) => thing.getClientRects().length > 0);
  return shown.map((thing) => ({ name: name(thing), box: boxOf(thing) }));
}

/** The top bar's things shown, whether its stripe is shown, and the glass's color, which its paint roller steps. */
function topBarShown(): object {
  const stripe = document.querySelector('.top-bar .stripe');
  const isStripeShown = (stripe?.getClientRects().length ?? 0) > 0;
  return { things: topBar(), is_stripe_shown: isStripeShown, glass: document.documentElement.dataset.glass };
}

/** The sidebar's heading, the words of its list's rows, its groups' headings left out, and the boxes of its filter box
 * and of the filter box's row. */
function sidebar(): object {
  const heading = document.querySelector('.sidebar-heading')?.textContent ?? '';
  const lines = [...document.querySelectorAll('.sidebar .table-row:not(.heading)')];
  const isGroupHeading = (line: Element) => line.classList.contains('group-heading');
  const rows = lines.filter((line) => !isGroupHeading(line)).map((row) => row.textContent);
  // The group headings standing above the list's first row, which the keys pass on their way up from it.
  const headingsAbove = Math.max(
    lines.findIndex((line) => !isGroupHeading(line)),
    0,
  );
  const filter = boxOf(document.querySelector('.sidebar .filter'));
  const filterRow = boxOf(document.querySelector('.sidebar .filter-row'));
  // The scroll mark's track and block where the mark shows, none where it is not drawn.
  const shownBox = (element: Element | null) => (element?.getClientRects().length ? boxOf(element) : null);
  const track = shownBox(document.querySelector(`.sidebar .${SCROLL_MARK}`));
  const block = shownBox(document.querySelector(`.sidebar .${SCROLL_BLOCK}`));
  // How far right the rows' pictures reach, none where no row shows one.
  const icons = [...document.querySelectorAll('.sidebar .row-icon .icon')].map((icon) => icon.getBoundingClientRect());
  const iconsRight = icons.length > 0 ? Math.max(...icons.map((icon) => icon.right)) : null;
  // How far the page's glass ends below the sidebar's glass.
  const [pageGlass, sidebarGlass] = [document.querySelector('.glass-stack'), document.querySelector('.sidebar-glass')];
  const glassGap =
    pageGlass && sidebarGlass
      ? pageGlass.getBoundingClientRect().bottom - sidebarGlass.getBoundingClientRect().bottom
      : null;
  return {
    heading,
    rows,
    headings_above: headingsAbove,
    filter,
    filter_row: filterRow,
    track,
    block,
    icons_right: iconsRight,
    glass_gap: glassGap,
  };
}

/** Every name on the glass: its text, what it carries for the mouse-over, and whether it is cut. */
function names(): object[] {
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
function pluses(): object[] {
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
  const pairs = places.slice(1).map((right, at): [HTMLElement, HTMLElement] => [places[at], right]);
  return pairs.filter(([left, right]) => {
    const [one, other] = [left.getBoundingClientRect(), right.getBoundingClientRect()];
    return one.top === other.top && one.right <= other.left;
  });
}

/** Each point across the room between two places side by side on Arrange's grid where a drop would land on other than
 * the nearer of the two or a part of it, such as a half of a track's header, measured along the row's middle: the two places' targets and the point's distance from the
 * first's box. */
function gaps(): object[] {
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

/** A set file dropped on the window, sent as the window sends a person's drop, once its answer is applied. */
async function dropFile(path: string): Promise<null> {
  send({ kind: UiUserInputKinds.Dropped, path });
  await lastAnswer;
  return null;
}

/** The button or icon a person would point at by what it says under the pointer. */
function titled(hint: string): HTMLElement | undefined {
  const clickable = [...document.querySelectorAll<HTMLElement>('[data-action], [data-target][title]')];
  return clickable.find((element) => element.title === hint);
}

/** The button or icon a person would point at by what it says under the pointer, clicked: its classes after the
 * answer. */
async function button(hint: string): Promise<object> {
  const found = titled(hint);
  if (!found) {
    return { error: `no button says ${hint}` };
  }
  clickOn(found);
  await lastAnswer;
  await painted();
  return { classes: titled(hint)?.className ?? null };
}

/** How long a person holds the mouse's button down in a click, after the page has answered the press. */
const PRESS_TIME = 80;

/** A row of the sidebar by its words, or a mode icon by what it says under the pointer, pressed as a person presses it:
 * the button down on its middle, held while the page answers and draws and a moment more, then let go on whatever
 * is drawn under the pointer by then; the page's answer awaited. */
async function pressInSidebar(text: string): Promise<object> {
  const found = named(text, 'sidebar') ?? titled(text);
  if (!found) {
    return { error: `nothing in the sidebar or its mode icons says ${text}` };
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
async function clickShade(): Promise<object> {
  const shade = document.querySelector('.subwindow-shade');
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
async function typeFilter(text: string): Promise<object> {
  const box = document.querySelector<HTMLInputElement>('.sidebar .filter');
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
  return { taken, rows: document.querySelectorAll('.sidebar .table-row').length };
}

/** A text typed into the box of the dialog open, in place of its text, as a person selects it all and types; the box's
 * text after, and the kinds of element that join its characters into one sign (rule 31). */
async function typeBox(text: string): Promise<object> {
  const box = document.querySelector<HTMLInputElement>('.subwindow .dialog-box');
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
function filterBox(): object {
  const box = document.querySelector<HTMLInputElement>('.sidebar .filter');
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
async function systemItem(event: string, isInBox: boolean): Promise<object> {
  const box = document.querySelector<HTMLInputElement>('.sidebar .filter');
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

type SubwindowShown = {
  title: string;
  rows: string[];
  is_in_place: boolean;
  width: number;
  height: number;
  cut: string[];
};

/** The subwindow over the page, a dialog or a dropdown: its title (a dropdown's is the words of the thing it opened
 * from), its shown rows' words, its size, what of it shows cut (layout rule 16), and whether it stands where it
 * belongs: a dropdown just below or just above the thing it opened from, less than that thing's height away, its left
 * edge on that thing's and at least as wide; a dialog boxed inside the page's glass. None where no subwindow is open. */
function subwindow(): SubwindowShown | null {
  const frame = document.querySelector<HTMLElement>('.subwindow, .dropdown');
  if (!frame) {
    return null;
  }
  const shownRows = [...frame.querySelectorAll('.table-row')].filter((row) => !row.closest(`.${UNSEEN_TAB}`));
  const rows = shownRows.map((row) => row.textContent);
  const box = frame.getBoundingClientRect();
  const shown = { rows, width: box.width, height: box.height, cut: dialogTabsWhole() };
  const anchor = frame.dataset.anchor ? anchorOf(frame.dataset.anchor) : null;
  if (!frame.dataset.anchor || !anchor) {
    const stack = document.querySelector('.glass-stack')?.getBoundingClientRect();
    const isBoxed = !frame.dataset.anchor && !!stack && isInside(box, stack) && !!frame.closest('.subwindow-shade');
    return { title: frame.querySelector('.subwindow-title')?.textContent ?? '', is_in_place: isBoxed, ...shown };
  }
  const under = anchorBox(anchor);
  const isWithin = (gap: number) => gap >= 0 && gap < under.height;
  const isNext = isWithin(box.top - under.bottom) || isWithin(under.top - box.bottom);
  const isLinedUp = Math.abs(box.left - under.left) < EDGE_GRAIN && box.width > under.width - EDGE_GRAIN;
  const title = words(anchor) ?? anchor.textContent;
  return { title, is_in_place: isNext && isLinedUp, ...shown };
}

/** The middle of a box, where a pointer is aimed at it. */
function middleOf(box: Box): [number, number] {
  return [box.left + box.width * HALF, box.top + box.height * HALF];
}

/** The middle of an element's box. */
function middle(element: Element): [number, number] {
  return middleOf(element.getBoundingClientRect());
}

/** The pointer moved as a person's is, a pixel at a time from one point to another: at each pixel the element it was
 * over gets a pointerout where the element under it changes, and the element under it a pointermove. */
function movePointer(from: [number, number], to: [number, number]): void {
  const steps = Math.ceil(Math.max(Math.abs(to[0] - from[0]), Math.abs(to[1] - from[1])));
  let over = document.elementFromPoint(...from) ?? document.body;
  for (let step = 1; step <= steps; step += 1) {
    const [clientX, clientY] = [0, 1].map((axis) => from[axis] + ((to[axis] - from[axis]) * step) / steps);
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
async function pointerLeaves(): Promise<object> {
  const dropdown = document.querySelector<HTMLElement>('.dropdown');
  const anchor = dropdown?.dataset.anchor ? anchorOf(dropdown.dataset.anchor) : null;
  const row = dropdown?.querySelector('.table-row');
  const elsewhere = document.querySelector('.glass-stack');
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

/** Whether the cursor, moved by an arrow from a field, landed where the fields stand say: Up and Down on the next
 * field of the field's own column where it has one, else on a field of a band above or below (Up else on a tab),
 * never on another column of the field's own band; Left and Right in the field's own band. */
function isRightLanding(field: Element, key: string, landed: Element | null | undefined): boolean {
  const band = field.closest(`.${COLUMN_ROW}`);
  const own = [...(field.closest('.column')?.querySelectorAll('.field') ?? [])];
  const at = own.indexOf(field);
  const next = key === UP ? own[at - 1] : key === DOWN ? own[at + 1] : undefined;
  const landedBand = landed?.closest(`.${COLUMN_ROW}`);
  if (key === LEFT || key === RIGHT) {
    return landedBand === band;
  }
  if (next) {
    return landed === next;
  }
  return landedBand !== band || landed === field || (key === UP && !!landed?.classList.contains('tab'));
}

/** Each arrow pressed once from each field on the glass, the walk going on from where each lands while that field
 * has an arrow left to press, a field clicked (its dropdown, if it opens one, closed) only where the walk starts
 * anew: the problems found where the cursor lands against the rule of moving by where fields stand. */
async function arrows(): Promise<string[]> {
  const fields = [...(shownGlass()?.querySelectorAll<HTMLElement>('.field') ?? [])];
  const untried = new Map<Element, string[]>(fields.map((field) => [field, [UP, DOWN, LEFT, RIGHT]]));
  const problems: string[] = [];
  const cursorAtGlass = () => shownGlass()?.querySelector('.cursor');
  let at = cursorAtGlass();
  for (const field of fields) {
    let from: Element | null | undefined = field;
    while (from) {
      const key = untried.get(from)?.shift();
      if (!key) {
        break;
      }
      if (at !== from) {
        clickOn(from);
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

/** The page's text on the glass, less its legend, whose keys follow the cursor as it goes onto a field. */
function pageText(glass: HTMLElement): string {
  const copy = glass.cloneNode(true);
  if (copy instanceof HTMLElement) {
    copy.querySelector(PAGE_LEGEND)?.remove();
  }
  return copy.textContent ?? '';
}

/** The legend at the foot of the page's glass. */
const PAGE_LEGEND = '.page-legend';

/** Each choice field on the glass clicked open and closed by ESC: the problems found, by the field's label, where its
 * dropdown does not open with choices next to it, each shown whole, the page under it changes, or ESC leaves it
 * open. */
async function dropdowns(): Promise<string[]> {
  const fields = [...(shownGlass()?.querySelectorAll('.field') ?? [])].filter((field) =>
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
    const frame = document.querySelector('.dropdown')?.getBoundingClientRect();
    const cursorRow = document.querySelector('.dropdown .table-row.cursor')?.getBoundingClientRect();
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

/** The glass's row of tabs after its after-chevron is clicked a number of times: whether more tabs lie before and
 * after, and whether the row fits the glass. */
async function tabEnds(chevrons: number): Promise<object> {
  const row = shownGlass()?.querySelector<HTMLElement>('.tabs-row');
  if (!row) {
    return { error: 'no row of tabs is on the glass' };
  }
  for (let click = 0; click < chevrons; click += 1) {
    const chevron = row.querySelector('.chevron.after');
    if (chevron) {
      clickOn(chevron);
    }
    await painted();
  }
  const glass = shownGlass();
  if (!glass) {
    return { error: 'no glass is shown after the chevrons' };
  }
  return {
    before: row.hasAttribute('data-more-before'),
    after: row.hasAttribute('data-more-after'),
    fits: isInside(row.getBoundingClientRect(), glass.getBoundingClientRect()),
  };
}

/** Before a key's web name, the words that say Shift or Control is held with it ("Shift+Tab", "Control+z"). */
const SHIFT = 'Shift+';
const CONTROL = 'Control+';

/** A key pressed on the page as a person presses it, by its web name, Shift or Control held where the name says so. */
function pressKey(name: string, isRepeat = false): void {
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

/** The action of the top bar's button under the keys' cursor; none while the keys are elsewhere. */
function topBarCursor(): string | null {
  return document.querySelector<HTMLElement>('.top-bar .cursor')?.dataset.action ?? null;
}

/** An arrow pressed on the page as one held down and answered, the cursor staying at the page's edge: held, it never
 * crosses to the sidebar (1454 A); Up past the page's top gives the keys to the top bar, and Down brings them back. */
async function stepOnPage(key: string): Promise<void> {
  pressKey(key, true);
  await lastAnswer;
  if (topBarCursor() === null) {
    return;
  }
  pressKey(DOWN);
  await lastAnswer;
}

/** Keys pressed in turn, untimed, each answered before the next, the last one's change painted. */
async function pressAll(keys: string[]): Promise<object> {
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
async function pressUntilStopped(key: string): Promise<object> {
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

async function press(keys: string[], count: number): Promise<object> {
  const ownWork: number[] = [];
  const whole: number[] = [];
  let paintedFirst = 0;
  let unchanged = 0;
  watchFrames(true);
  for (let index = 0; index < count; index += 1) {
    await new Promise((resolve) => setTimeout(resolve, Math.random() * FRAME));
    const key = keys[index % keys.length];
    const before = shownText();
    const started = performance.now();
    pressKey(key);
    const applied = await lastAnswer;
    const { frame, end } = await painted();
    ownWork.push(applied - started);
    whole.push(end - started);
    if (!frameStarts.some((start) => start > started && start < frame - SAME_FRAME)) {
      paintedFirst += 1;
    }
    if (shownText() === before) {
      unchanged += 1;
    }
  }
  watchFrames(false);
  return { count, own_work: spread(ownWork), whole: spread(whole), painted_first: paintedFirst, unchanged };
}

/** The titles of the glass's tabs, in their row's order. */
function tabTitles(): string[] {
  const titles = shownGlass()?.querySelectorAll('.tabs .tab .tab-title') ?? [];
  return [...titles].map((title) => title.textContent);
}

/** Every thing the window shows under the keys' cursor where the keys are: in the subwindow open, which alone takes
 * them, what it opened from still showing its own; else anywhere a person sees it (on the glass shown, not one covered by it,
 * and off the glass), by its words or its classes. */
function cursors(): string[] {
  const glass = shownGlass();
  const isSeen = (element: Element) => [null, glass].includes(element.closest<HTMLElement>('.glass'));
  const keys = document.querySelector('.subwindow, .dropdown') ?? document;
  return [...keys.querySelectorAll('.cursor')].filter(isSeen).map((element) => words(element) ?? element.className);
}

/** The thing holding the web engine's focus, by its classes, where it is anything but the page itself or a text box
 * the person is typing into: the sidebar's filter box while Rust has the keys in it, or the box of a dialog open; none
 * where nothing else does. A box left holding the focus would take the arrows from llamatron. */
function focused(): string | null {
  const element = document.activeElement;
  if (!element || element === document.body) {
    return null;
  }
  const isFilterTyped =
    element.classList.contains('filter') &&
    document.querySelector('.sidebar')?.getAttribute('data-keys-in') === 'Filter';
  const isDialogBox = element.classList.contains('dialog-box') && element.closest('.subwindow') !== null;
  if (isFilterTyped || isDialogBox) {
    return null;
  }
  return element.className || element.tagName;
}

/** Everything one stop of a walk through the window reads at once: the regions' boxes, the layout rules broken, the
 * top bar, the tabs drawn without an icon, the buttons silent under the pointer, how the page area is
 * covered, what the glass shows, the titles of its tabs, what shows the keys' cursor, and what holds the web
 * engine's focus. */
function stop(): object {
  return {
    cursors: cursors(),
    focused: focused(),
    regions: regions(),
    layout: brokenRules(),
    top_bar: topBar(),
    tabs_without_icon: tabsWithoutIcon(),
    untitled: untitled(),
    covering: covering(),
    shown: shown(),
    tabs: tabTitles(),
  };
}

/** The steps a key or a click takes, whose answer also says what holds the web engine's focus after them, as the tour
 * checks after each. */
const FOCUS_STEPS: string[] = [STEP.Keys, STEP.Click, STEP.ClickRow, STEP.ClickPlace, STEP.PressInSidebar];

/** A step of the door run once the page has settled (but for a boot's steps), its answer written as the door's text,
 * a key's or a click's with what then holds the web engine's focus. */
async function run(text: string): Promise<string> {
  const step = JSON.parse(text) as DoorStep;
  if (!BOOT_STEPS.includes(step.step)) {
    await settled();
  }
  if (step.step === STEP.Ready) {
    return 'ready';
  }
  const answered = await answer(step);
  return JSON.stringify(FOCUS_STEPS.includes(step.step) ? { ...(answered as object), focused: focused() } : answered);
}

/** The headings of the glass's sections, in order. */
function sectionHeadings(): string[] {
  return [...(shownGlass()?.querySelectorAll('.sections .section-heading .cell') ?? [])].map((row) => row.textContent);
}

/** The steps that act with the pointer, as a person's mouse does. */
const POINTER_STEPS = [
  STEP.Click,
  STEP.ClickRow,
  STEP.ClickPlace,
  STEP.PressInSidebar,
  STEP.Drag,
  STEP.DragOver,
  STEP.DragRowOver,
  STEP.LetGo,
  STEP.DragDrawing,
  STEP.ClickRowCell,
  STEP.DoubleClick,
  STEP.ClickToggle,
  STEP.ClickShade,
  STEP.PointerLeaves,
  STEP.ClickBlank,
  STEP.PointOver,
] as const;
type PointerStep = Extract<DoorStep, { step: (typeof POINTER_STEPS)[number] }>;
type AnsweredStep = Exclude<DoorStep, { step: typeof STEP.Ready }>;

function isPointerStep(step: AnsweredStep): step is PointerStep {
  return (POINTER_STEPS as readonly string[]).includes(step.step);
}

/** What a step that acts with the pointer answers. */
async function answerPointer(step: PointerStep): Promise<unknown> {
  switch (step.step) {
    case STEP.Click:
      return click(step.text);
    case STEP.ClickRow:
      return click(step.text, 'sidebar');
    case STEP.ClickPlace:
      return clickPlace(step.target, step.count);
    case STEP.PressInSidebar:
      return pressInSidebar(step.text);
    case STEP.Drag:
      return drag(step.label, step.to, step.moves);
    case STEP.DragOver:
      return dragOver(step.from, step.onto);
    case STEP.DragRowOver:
      return dragOver(step.from, step.onto, 'sidebar');
    case STEP.LetGo:
      return letGo();
    case STEP.DragDrawing:
      return dragDrawing(step.from, step.to);
    case STEP.ClickRowCell:
      return clickRowCell(step.label);
    case STEP.DoubleClick:
      return doubleClick(step.text);
    case STEP.ClickToggle:
      return clickToggle(step.label);
    case STEP.ClickShade:
      return clickShade();
    case STEP.PointerLeaves:
      return pointerLeaves();
    case STEP.ClickBlank:
      return clickBlank(step.in_sidebar);
    case STEP.PointOver:
      return pointOver(step.at);
  }
}

/** What a step of the door answers. */
async function answer(step: AnsweredStep): Promise<unknown> {
  if (isPointerStep(step)) {
    return answerPointer(step);
  }
  switch (step.step) {
    case STEP.Stop:
      return stop();
    case STEP.Press:
      return press(step.keys, step.count);
    case STEP.Keys:
      return pressAll(step.keys);
    case STEP.KeyUntilStopped:
      return pressUntilStopped(step.key);
    case STEP.Boxes:
      return fieldBoxes();
    case STEP.Cursor:
      return cursor();
    case STEP.Field:
      return field(step.label);
    case STEP.GlassType:
      return glassType();
    case STEP.ScrollGrid:
      return scrollGrid();
    case STEP.ScrollMark:
      return scrollMark(SCROLLED_PLACES[step.place], step.across);
    case STEP.Names:
      return names();
    case STEP.Pluses:
      return pluses();
    case STEP.Gaps:
      return gaps();
    case STEP.DropFile:
      return dropFile(step.path);
    case STEP.Sections:
      return sectionHeadings();
    case STEP.TopBar:
      return topBarShown();
    case STEP.Button:
      return button(step.hint);
    case STEP.TypeFilter:
      return typeFilter(step.text);
    case STEP.Subwindow:
      return subwindow();
    case STEP.Dropdowns:
      return dropdowns();
    case STEP.Arrows:
      return arrows();
    case STEP.TypeBox:
      return typeBox(step.text);
    case STEP.FilterBox:
      return filterBox();
    case STEP.SystemItem:
      return systemItem(step.event, step.in_box);
    case STEP.TabEnds:
      return tabEnds(step.chevrons);
    case STEP.Back:
      return back();
    case STEP.Columns:
      return columns(step.chevrons);
    case STEP.Open:
      return open(step.text);
    case STEP.Sidebar:
      return sidebar();
    case STEP.Reach:
      return reach();
    case STEP.Boot:
      return bootReport();
    case STEP.BootAt:
      return stopBootAt(step.time);
    case STEP.BootEnd:
      return letBootEnd();
  }
}

export function openDoor(): void {
  void onDoorStep((text) => run(text).catch((error: unknown) => JSON.stringify({ error: String(error) })));
}
