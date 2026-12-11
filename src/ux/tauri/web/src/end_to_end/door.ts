// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
// The test door's half in the page: runs each step it is sent through the same listeners a person's key or pointer
// reaches, times a key from its press to the frame that shows its change, and reads the glass for the layout rules.
import { onDoorStep } from '../bridge';
import { lastAnswer } from '../input';
import { brokenRules, fieldBoxes, shownGlass } from './layout_rules';

type DoorStep =
  | { step: 'Ready' }
  | { step: 'Regions' }
  | { step: 'Press'; keys: string[]; count: number }
  | { step: 'Click'; text: string }
  | { step: 'Drag'; label: string; to: number; moves: number }
  | { step: 'Layout' }
  | { step: 'Boxes' }
  | { step: 'Cursor' }
  | { step: 'TabsWithoutIcon' };

/** Where on a gauge a drag starts, as a share of its width. */
const DRAG_START = 0.1;

/** The page's regions, by the names the door reports them under. */
const REGIONS = { top_bar: '.top-bar', sidebar: '.sidebar', page: '.page-frame', info_bar: '.info-bar' };
/** The engine's clock has a grain of a whole millisecond, so two callbacks of one frame may read this far apart. */
const SAME_FRAME = 4;
/** The longest wait before a press, so that presses arrive at every phase of the screen's refresh as a person's do. */
const FRAME = 16;
const NINETY_FIFTH = 0.95;

function regions(): object {
  return Object.fromEntries(
    Object.entries(REGIONS).map(([name, selector]) => {
      const box = document.querySelector(selector)?.getBoundingClientRect();
      return [name, box ? { left: box.left, top: box.top, width: box.width, height: box.height } : null];
    }),
  );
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

/** The element on the glass a person would point at by its words: a tab's title or a field's label. */
function named(text: string): HTMLElement | undefined {
  const targets = shownGlass()?.querySelectorAll<HTMLElement>('[data-target]') ?? [];
  return [...targets].find((element) => element.querySelector('.tab-title, .label')?.textContent === text);
}

function pointer(type: string, element: EventTarget, clientX: number, clientY: number): void {
  const init = { bubbles: true, cancelable: true, pointerId: 1, isPrimary: true, button: 0, buttons: 1, detail: 1 };
  element.dispatchEvent(new PointerEvent(type, { ...init, clientX, clientY }));
}

/** A click on the named thing, answered and painted. */
async function click(text: string): Promise<object> {
  const element = named(text);
  if (!element) return { error: `nothing on the glass is named ${text}` };
  const box = element.getBoundingClientRect();
  pointer('pointerdown', element, box.left + box.width / 2, box.top + box.height / 2);
  pointer('pointerup', element, box.left + box.width / 2, box.top + box.height / 2);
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

/** Once every slide on the page has ended, so that what is pointed at or measured stands where it stays. Presses never
 * wait for it, as a person's never do. */
async function settled(): Promise<void> {
  await Promise.all(document.getAnimations().map((animation) => animation.finished));
}

/** The words of whatever the cursor is on. */
function cursor(): object {
  const marked = shownGlass()?.querySelector('.cursor');
  return { text: marked?.querySelector('.tab-title, .label')?.textContent ?? null };
}

/** The titles of the tabs drawn without an icon. */
function tabsWithoutIcon(): string[] {
  const tabs = shownGlass()?.querySelectorAll<HTMLElement>('.tabs .tab') ?? [];
  return [...tabs].filter((tab) => !tab.querySelector('.icon')).map((tab) => tab.textContent ?? '');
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
  }
}

export function openDoor(): void {
  void onDoorStep((text) => run(text).catch((error: unknown) => JSON.stringify({ error: String(error) })));
}
