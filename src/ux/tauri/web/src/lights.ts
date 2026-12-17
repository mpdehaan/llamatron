// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
// The screen-rate loop, outside the toolkit for speed: while anything plays or blinks, it asks Rust for the lights once
// a frame and moves the clock and each light's element directly, from a table of each light's elements made once for
// each description applied, writing only what changed since the last frame; it moves each drawing's play head to the
// dot the report gives; where the step playing of the pattern shown moves, it asks for the page again, which draws
// that step's glow.
import { lights, refresh } from './bridge';
import type { UiLightReport, UiLightState } from './generated/descriptions';
import { PLAY_HEAD_DOT_TOKEN, PLAY_HEAD_LAYER_CLASS } from './widgets/Drawing';

/** The states that move: a playing light's clock, and the blinking of a light queued to start or stop. */
const MOVING: UiLightState[] = ['Playing', 'QueuedToStart', 'QueuedToStop'];

let isRunning = false;
/** The step of the pattern shown that played at the last frame. */
let lastStep: number | null = null;
/** Each light's elements on the page, the state each light was last given, and the clock's text last written. */
let elements = new Map<number, HTMLElement[]>();
let lastStates = new Map<number, UiLightState>();
let lastClock: string | null = null;

/** Finds each light's elements anew, as a description applied may have drawn them again, and forgets what was
 * written, so that the next frame writes every light and the clock. */
function findLights(): void {
  elements = new Map();
  for (const element of document.querySelectorAll<HTMLElement>('[data-light]')) {
    const light = Number(element.dataset.light);
    elements.set(light, [...(elements.get(light) ?? []), element]);
  }
  lastStates = new Map();
  lastClock = null;
}

/** Each drawing's layer of the line of the moment playing, slid to the dot across the report gives, shown only while
 * it gives one. */
function movePlayHeads(dot: number | null): void {
  for (const layer of document.querySelectorAll<SVGSVGElement>(`.${PLAY_HEAD_LAYER_CLASS}`)) {
    if (dot === null) {
      delete layer.dataset.shown;
      continue;
    }
    layer.style.setProperty(PLAY_HEAD_DOT_TOKEN, String(dot));
    layer.dataset.shown = '';
  }
}

function show(report: UiLightReport): void {
  movePlayHeads(report.play_head);
  const clock = document.querySelector('.clock');
  if (clock && report.clock_text !== lastClock) {
    clock.textContent = report.clock_text;
    lastClock = report.clock_text;
  }
  for (const reading of report.lights) {
    if (lastStates.get(reading.light) === reading.state) {
      continue;
    }
    lastStates.set(reading.light, reading.state);
    for (const element of elements.get(reading.light) ?? []) {
      element.dataset.state = reading.state;
    }
  }
}

async function frame(): Promise<void> {
  const report = await lights();
  show(report);
  if (report.playing_step !== lastStep) {
    lastStep = report.playing_step;
    await refresh();
  }
  isRunning = report.playing_step !== null || report.lights.some((reading) => MOVING.includes(reading.state));
  if (isRunning) {
    requestAnimationFrame(() => {
      void frame();
    });
  }
}

/** Finds the lights of the description just applied, and starts the loop where it is not running; asked after each
 * description applied, as an input may start playing. */
export function watchLights(): void {
  findLights();
  if (isRunning) {
    return;
  }
  isRunning = true;
  requestAnimationFrame(() => {
    void frame();
  });
}
