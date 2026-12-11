// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
// The test door's half in the page: runs each step it is sent through the same listeners a person's key or pointer
// reaches, times a key from its press to the frame that shows its change, and reads what is shown for the layout
// rules.
import { onDoorStep } from '../bridge';
import { lastAnswer } from '../input';
import { SCROLL_AREA, SCROLL_BOX } from '../widgets/scrolling';
import { CUT, brokenRules, fieldBoxes, isInside, shownGlass } from './layout_rules';

type DoorStep =
  | { step: 'Ready' }
  | { step: 'Regions' }
  | { step: 'Press'; keys: string[]; count: number }
  | { step: 'Click'; text: string }
  | { step: 'Drag'; label: string; to: number; moves: number }
  | { step: 'Layout' }
  | { step: 'Boxes' }
  | { step: 'Cursor' }
  | { step: 'TabsWithoutIcon' }
  | { step: 'ScrollGrid' }
  | { step: 'ScrollArrow'; down: boolean; count: number }
  | { step: 'Names' }
  | { step: 'Covering' }
  | { step: 'Button'; hint: string }
  | { step: 'TypeFilter'; text: string }
  | { step: 'Subwindow' }
  | { step: 'TabEnds'; chevrons: number }
  | { step: 'FilterBox' }
  | { step: 'SystemItem'; event: string; in_box: boolean };

/** Where on a gauge a drag starts, as a share of its width. */
const DRAG_START = 0.1;

/** The page's regions, by the names the door reports them under; the glass the person sees is reported beside them. */
const REGIONS = {
  top_bar: '.top-bar',
  sidebar: '.sidebar',
  page: '.page-frame',
  stripe: '.stripe',
  info_bar: '.info-bar',
};
/** The engine's clock has a grain of a whole millisecond, so two callbacks of one frame may read this far apart. */
const SAME_FRAME = 4;
/** The longest wait before a press, so that presses arrive at every phase of the screen's refresh as a person's do. */
const FRAME = 16;
const NINETY_FIFTH = 0.95;
/** The words a thing on the page is pointed at by: a tab's title, a field's label, a table's cell or a name. */
const WORDS = '.tab-title, .label, .cell, .name';

type Box = { left: number; top: number; width: number; height: number };

function boxOf(element: Element | null | undefined): Box | null {
  const box = element?.getBoundingClientRect();
  return box ? { left: box.left, top: box.top, width: box.width, height: box.height } : null;
}

function regions(): object {
  const named = Object.entries(REGIONS).map(([name, selector]) => [name, boxOf(document.querySelector(selector))]);
  return { ...Object.fromEntries(named), glass: boxOf(shownGlass()) };
}

/** Every frame's start while a run lasts, to tell whether a frame went by between a key and its paint. */
const frameStarts: number[] = [];
let isWatching = false;

function watchFrames(on: boolean): void {
  isWatching = on;
  frameStarts.length = 0;
  const each = () => {
    if (!isWatching) return;
    frameStarts.push(performance.now());
    requestAnimationFrame(each);
  };
  if (on) requestAnimationFrame(each);
}

/** The next frame: when its callback ran, before style, layout and paint, and when a message posted from it ran,
 * after them. */
function painted(): Promise<{ frame: number; end: number }> {
  return new Promise((resolve) =>
    requestAnimationFrame(() => {
      const frame = performance.now();
      const channel = new MessageChannel();
      channel.port1.onmessage = () => resolve({ frame, end: performance.now() });
      channel.port2.postMessage(null);
    }),
  );
}

function spread(values: number[]): object {
  const sorted = [...values].sort((a, b) => a - b);
  const at = (share: number) => sorted[Math.max(0, Math.ceil(sorted.length * share) - 1)];
  return { median: at(1 / 2), p95: at(NINETY_FIFTH), slowest: sorted[sorted.length - 1] };
}

/** What the window draws, marks such as the cursor's included. */
const shownText = () => document.getElementById('window')?.innerHTML ?? '';

/** The words of a thing on the page. */
function words(element: Element | null | undefined): string | null {
  return element?.querySelector(WORDS)?.textContent ?? null;
}

/** The thing a person would point at by its words, on the glass they see first, then in the sidebar. */
function named(text: string): HTMLElement | undefined {
  const regions = [shownGlass(), document.querySelector('.sidebar')];
  const targets = regions.flatMap((region) => [...(region?.querySelectorAll<HTMLElement>('[data-target]') ?? [])]);
  return targets.find((element) => words(element) === text);
}

function pointer(type: string, element: EventTarget, clientX: number, clientY: number): void {
  const init = { bubbles: true, cancelable: true, pointerId: 1, isPrimary: true, button: 0, buttons: 1, detail: 1 };
  element.dispatchEvent(new PointerEvent(type, { ...init, clientX, clientY }));
}

/** A click in the middle of an element, through the page's one pointer listener. */
function clickOn(element: Element): void {
  const box = element.getBoundingClientRect();
  pointer('pointerdown', element, box.left + box.width / 2, box.top + box.height / 2);
  pointer('pointerup', element, box.left + box.width / 2, box.top + box.height / 2);
}

/** A click on the named thing, answered and painted. */
async function click(text: string): Promise<object> {
  const element = named(text);
  if (!element) return { error: `nothing on the glass is named ${text}` };
  clickOn(element);
  await lastAnswer;
  await painted();
  return fieldBoxes();
}

/** A drag along the named field's gauge to a share of its width, in moves a frame apart; the value's text after. */
async function drag(label: string, to: number, moves: number): Promise<object> {
  const gauge = named(label)?.querySelector<HTMLElement>('.gauge');
  if (!gauge) return { error: `no gauge is named ${label}` };
  const box = gauge.getBoundingClientRect();
  const middle = box.top + box.height / 2;
  const along = (share: number) => box.left + box.width * share;
  pointer('pointerdown', gauge, along(DRAG_START), middle);
  for (let move = 1; move <= moves; move += 1) {
    pointer('pointermove', gauge, along(DRAG_START + ((to - DRAG_START) * move) / moves), middle);
    await painted();
  }
  pointer('pointerup', gauge, along(to), middle);
  await lastAnswer;
  await painted();
  return { value: named(label)?.querySelector('.value')?.textContent ?? null };
}

/** Once every slide on the page has ended, so that what is pointed at or measured stands where it stays; a light's
 * blinking never ends and is not waited for. Presses never wait for it, as a person's never do. */
async function settled(): Promise<void> {
  const slides = document
    .getAnimations()
    .filter((animation) => animation.effect?.getComputedTiming().iterations !== Infinity);
  await Promise.all(slides.map((animation) => animation.finished));
}

/** The words of whatever the cursor is on, on the glass and in the sidebar, and whether the sidebar's is in view inside
 * the area its list scrolls in. */
function cursor(): object {
  const row = document.querySelector('.sidebar .cursor');
  const area = row?.closest(`.${SCROLL_AREA}`);
  const isInView = row && area ? isInside(row.getBoundingClientRect(), area.getBoundingClientRect()) : false;
  return { text: words(shownGlass()?.querySelector('.cursor')), sidebar: words(row), is_sidebar_in_view: isInView };
}

/** The titles of the tabs drawn without an icon. */
function tabsWithoutIcon(): string[] {
  const tabs = shownGlass()?.querySelectorAll<HTMLElement>('.tabs .tab') ?? [];
  return [...tabs].filter((tab) => !tab.querySelector('.icon')).map((tab) => tab.textContent ?? '');
}

/** Arrange's grid scrolled to its far corner: how far it went down and across, and where the first track's header and
 * the first scene's header stood before and after. */
async function scrollGrid(): Promise<object> {
  const grid = shownGlass()?.querySelector<HTMLElement>('.arrange-grid');
  if (!grid) return { error: 'Arrange is not shown' };
  const places = () => ({
    header: boxOf(grid.querySelector('.track-header')),
    scene: boxOf(grid.querySelector('.scene-header')),
  });
  const before = places();
  grid.scrollTop = grid.scrollHeight;
  grid.scrollLeft = grid.scrollWidth;
  await painted();
  return { down: grid.scrollTop, across: grid.scrollLeft, before, after: places() };
}

/** A scroll arrow of the glass's box clicked a number of times: the box's place before and after, the rows its area
 * moved, and how far the glass itself scrolled. */
async function scrollArrow(down: boolean, count: number): Promise<object> {
  const glass = shownGlass();
  const box = glass?.querySelector<HTMLElement>(`.${SCROLL_BOX}`);
  const area = box?.querySelector<HTMLElement>(`.${SCROLL_AREA}`);
  const arrow = box?.querySelector(`[data-scroll-rows="${down ? 1 : -1}"]`);
  if (!glass || !box || !area || !arrow) return { error: 'no box with scroll arrows is on the glass' };
  const before = boxOf(box);
  const row = area.firstElementChild?.getBoundingClientRect().height ?? 1;
  for (let click = 0; click < count; click += 1) {
    clickOn(arrow);
    await painted();
  }
  return { before, after: boxOf(box), rows: Math.round(area.scrollTop / row), glass: glass.scrollTop };
}

/** Whether an element shows at its middle, nothing drawn over it there. */
function showsAtItsMiddle(element: Element, area: DOMRect): boolean {
  const box = element.getBoundingClientRect();
  const [x, y] = [box.left + box.width / 2, box.top + box.height / 2];
  const isInArea = x > area.left && x < area.right && y > area.top && y < area.bottom;
  const onTop = isInArea ? document.elementFromPoint(x, y) : null;
  return onTop !== null && element.contains(onTop);
}

/** How the page area is covered: whether the glass the person sees lies whole inside it, how far the area or that
 * glass is scrolled, how many of Arrange's headers and cells show, the stripe's caption, and the breadcrumbs. */
function covering(): object {
  const stack = document.querySelector<HTMLElement>('.glass-stack');
  const glass = shownGlass();
  if (!stack || !glass) return { error: 'the glass is not shown' };
  const area = stack.getBoundingClientRect();
  const arrange = [...document.querySelectorAll('.arrange-grid [data-target]')];
  return {
    is_inside: isInside(glass.getBoundingClientRect(), area),
    scrolled: stack.scrollLeft + stack.scrollTop + glass.scrollLeft + glass.scrollTop,
    arrange_shown: arrange.filter((element) => showsAtItsMiddle(element, area)).length,
    stripe: document.querySelector('.stripe')?.textContent ?? '',
    breadcrumbs: [...document.querySelectorAll('.crumb')].map((crumb) => crumb.textContent ?? ''),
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

/** The button a person would point at by what it says under the pointer, clicked: its classes after the answer. */
async function button(hint: string): Promise<object> {
  const found = [...document.querySelectorAll<HTMLElement>('[data-action]')].find((element) => element.title === hint);
  if (!found) return { error: `no button says ${hint}` };
  clickOn(found);
  await lastAnswer;
  await painted();
  const after = [...document.querySelectorAll<HTMLElement>('[data-action]')].find((element) => element.title === hint);
  return { classes: after?.className ?? null };
}

/** Text typed into the sidebar's filter box a letter at a time, each key sent as a person's is: how many keys the page
 * took from the box, and how many rows the sidebar's list then shows. */
async function typeFilter(text: string): Promise<object> {
  const box = document.querySelector<HTMLInputElement>('.sidebar .filter');
  if (!box) return { error: 'the sidebar has no filter box' };
  clickOn(box);
  box.focus();
  let taken = 0;
  for (const letter of text) {
    const key = new KeyboardEvent('keydown', { key: letter, code: letter, bubbles: true, cancelable: true });
    if (!box.dispatchEvent(key)) taken += 1;
    box.value += letter;
    box.dispatchEvent(new Event('input', { bubbles: true }));
    await lastAnswer;
  }
  await painted();
  return { taken, rows: document.querySelectorAll('.sidebar .table-row').length };
}

/** The sidebar's filter box's text, all of it selected, the caret in the box. */
function filterBox(): object {
  const box = document.querySelector<HTMLInputElement>('.sidebar .filter');
  if (!box) return { error: 'the sidebar has no filter box' };
  box.focus();
  box.select();
  return { text: box.value };
}

/** A system's Edit item as the web engine raises it, by its clipboard event, in the sidebar's filter box or on the
 * page: whether the page took the engine's question whether the item is greyed (answering it is not), and whether it
 * took the item chosen. */
async function systemItem(event: string, inBox: boolean): Promise<object> {
  const box = document.querySelector<HTMLInputElement>('.sidebar .filter');
  if (!box) return { error: 'the sidebar has no filter box' };
  if (inBox) box.focus();
  else box.blur();
  const target = inBox ? box : document.body;
  const isTaken = (type: string) => !target.dispatchEvent(new ClipboardEvent(type, { bubbles: true, cancelable: true }));
  const isQuestionTaken = isTaken(`before${event}`);
  const isChoiceTaken = isTaken(event);
  await lastAnswer;
  return { is_question_taken: isQuestionTaken, is_choice_taken: isChoiceTaken };
}

/** The subwindow over the page: its title and its rows' words, none where no subwindow is open. */
function subwindow(): object | null {
  const frame = document.querySelector('.subwindow');
  if (!frame) return null;
  const rows = [...frame.querySelectorAll('.table-row')].map((row) => row.textContent ?? '');
  return { title: frame.querySelector('.subwindow-title')?.textContent ?? '', rows };
}

/** The glass's row of tabs after its after-chevron is clicked a number of times: whether more tabs lie before and
 * after, and whether the row fits the glass. */
async function tabEnds(chevrons: number): Promise<object> {
  const row = shownGlass()?.querySelector<HTMLElement>('.tabs-row');
  if (!row) return { error: 'no row of tabs is on the glass' };
  for (let click = 0; click < chevrons; click += 1) {
    const chevron = row.querySelector('.chevron.after');
    if (chevron) clickOn(chevron);
    await painted();
  }
  const glass = shownGlass()!.getBoundingClientRect();
  return {
    before: row.hasAttribute('data-more-before'),
    after: row.hasAttribute('data-more-after'),
    fits: isInside(row.getBoundingClientRect(), glass),
  };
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
    document.body.dispatchEvent(new KeyboardEvent('keydown', { key, code: key, bubbles: true, cancelable: true }));
    const applied = await lastAnswer;
    const { frame, end } = await painted();
    ownWork.push(applied - started);
    whole.push(end - started);
    if (!frameStarts.some((start) => start > started && start < frame - SAME_FRAME)) paintedFirst += 1;
    if (shownText() === before) unchanged += 1;
  }
  watchFrames(false);
  return { count, own_work: spread(ownWork), whole: spread(whole), painted_first: paintedFirst, unchanged };
}

async function run(text: string): Promise<string> {
  const step = JSON.parse(text) as DoorStep;
  if (step.step !== 'Press') await settled();
  switch (step.step) {
    case 'Ready':
      return 'ready';
    case 'Regions':
      return JSON.stringify(regions());
    case 'Press':
      return JSON.stringify(await press(step.keys, step.count));
    case 'Click':
      return JSON.stringify(await click(step.text));
    case 'Drag':
      return JSON.stringify(await drag(step.label, step.to, step.moves));
    case 'Layout':
      return JSON.stringify(brokenRules());
    case 'Boxes':
      return JSON.stringify(fieldBoxes());
    case 'Cursor':
      return JSON.stringify(cursor());
    case 'TabsWithoutIcon':
      return JSON.stringify(tabsWithoutIcon());
    case 'ScrollGrid':
      return JSON.stringify(await scrollGrid());
    case 'ScrollArrow':
      return JSON.stringify(await scrollArrow(step.down, step.count));
    case 'Names':
      return JSON.stringify(names());
    case 'Covering':
      return JSON.stringify(covering());
    case 'Button':
      return JSON.stringify(await button(step.hint));
    case 'TypeFilter':
      return JSON.stringify(await typeFilter(step.text));
    case 'Subwindow':
      return JSON.stringify(subwindow());
    case 'FilterBox':
      return JSON.stringify(filterBox());
    case 'SystemItem':
      return JSON.stringify(await systemItem(step.event, step.in_box));
    case 'TabEnds':
      return JSON.stringify(await tabEnds(step.chevrons));
  }
}

export function openDoor(): void {
  void onDoorStep((text) => run(text).catch((error: unknown) => JSON.stringify({ error: String(error) })));
}
