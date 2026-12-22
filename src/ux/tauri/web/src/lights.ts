// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
// The screen-rate loop, outside the toolkit for speed: while anything plays or blinks, it asks Rust for the lights once
// a frame and moves the clock and each light's element directly, from a table of each light's elements made again
// where they may have been drawn again, writing only what changed since the last frame; and it moves each play head to where the
// report places it, where playback stands at that moment, so that the line moves each frame by the time gone by: the
// pattern's to the dot across its drawing, each of Arrange's boxes' to the share across the box its light's reading
// gives. Where the report says the drawing scrolled to follow the play head, it asks for the description again first.
import { describeAgain, lights } from './bridge';
import { CLOCK } from './classNames';
import type { UiLightReport, UiLightState } from './generated/descriptions';
import {
  PLAY_HEAD_CLASS,
  PLAY_HEAD_DOT_TOKEN,
  PLAY_HEAD_LIGHT_ATTRIBUTE,
  PLAY_HEAD_SHARE_TOKEN,
} from './widgets/PlayHead';

/** The states that move: a playing light's clock, and the blinking of a light queued to start or stop. */
const MOVING: UiLightState[] = ['Playing', 'Looping', 'QueuedToStart', 'QueuedToStop'];
/** The attribute naming the light an element shows. */
const LIGHT_ATTRIBUTE = 'data-light';

let isRunning = false;
/** Whether what was drawn since the table was made may have drawn the lights again. */
let isTableOld = true;
/** Each light's elements on the page and its boxes' play heads, the state each light was last given, and the clock's
 * text last written. */
let elements = new Map<number, HTMLElement[]>();
let boxPlayHeads = new Map<number, HTMLElement[]>();
let lastStates = new Map<number, UiLightState>();
let lastClock: string | null = null;

/** The elements carrying an attribute that names a light, by the light each names. */
function byLight(attribute: string): Map<number, HTMLElement[]> {
  const found = new Map<number, HTMLElement[]>();
  for (const element of document.querySelectorAll<HTMLElement>(`[${attribute}]`)) {
    const light = Number(element.getAttribute(attribute));
    found.set(light, [...(found.get(light) ?? []), element]);
  }
  return found;
}

/** Has each light's elements found again, as after a region that shows any was drawn. */
export function forgetLights(): void {
  isTableOld = true;
}

/** Finds each light's elements and play heads anew, and forgets what was written, so that the next frame writes every
 * light and the clock. */
function findLights(): void {
  isTableOld = false;
  elements = byLight(LIGHT_ATTRIBUTE);
  boxPlayHeads = byLight(PLAY_HEAD_LIGHT_ATTRIBUTE);
  lastStates = new Map();
  lastClock = null;
}

/** A line of the moment playing slid to where the report places it, by the style sheet's token, shown only while it
 * places it. */
function movePlayHead(line: HTMLElement, token: string, place: number | null): void {
  if (place === null) {
    delete line.dataset.shown;
    return;
  }
  line.style.setProperty(token, String(place));
  line.dataset.shown = '';
}

function show(report: UiLightReport): void {
  for (const line of document.querySelectorAll<HTMLElement>(`.${PLAY_HEAD_CLASS}`)) {
    movePlayHead(line, PLAY_HEAD_DOT_TOKEN, report.play_head);
  }
  const clock = document.querySelector(`.${CLOCK}`);
  if (clock && report.clock_text !== lastClock) {
    clock.textContent = report.clock_text;
    lastClock = report.clock_text;
  }
  for (const reading of report.lights) {
    for (const line of boxPlayHeads.get(reading.light) ?? []) {
      movePlayHead(line, PLAY_HEAD_SHARE_TOKEN, reading.play_head);
    }
    if (lastStates.get(reading.light) === reading.state) {
      continue;
    }
    lastStates.set(reading.light, reading.state);
    for (const element of elements.get(reading.light) ?? []) {
      element.dataset.state = reading.state;
    }
  }
}

/** Shows the lights as Rust reports them now; whether anything goes on moving. */
async function showLights(): Promise<boolean> {
  const report = await lights();
  if (report.is_page_scrolled) {
    await describeAgain();
  }
  show(report);
  return report.is_playing || report.lights.some((reading) => MOVING.includes(reading.state));
}

/** One frame of the loop, which ends where nothing moves and where a call to Rust fails, the next description
 * starting it again. */
async function frame(): Promise<void> {
  isRunning = await showLights().catch(() => false);
  if (isRunning) {
    requestAnimationFrame(() => {
      void frame();
    });
  }
}

/** Finds the lights where they may have been drawn again, and starts the loop where it is not running; asked after
 * each description applied, as an input may start playing. */
export function watchLights(): void {
  if (isTableOld) {
    findLights();
  }
  if (isRunning) {
    return;
  }
  isRunning = true;
  requestAnimationFrame(() => {
    void frame();
  });
}
