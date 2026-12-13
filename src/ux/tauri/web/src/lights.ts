// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
// The screen-rate loop, outside the toolkit for speed: while anything plays or blinks, it asks Rust for the lights once
// a frame and moves the clock and each light's element directly.
import { lights } from './bridge';
import type { UiLightReport, UiLightState } from './generated/descriptions';

/** The states that move: a playing light's clock, and the blinking of a light queued to start or stop. */
const MOVING: UiLightState[] = ['Playing', 'QueuedToStart', 'QueuedToStop'];

let isRunning = false;

function show(report: UiLightReport): void {
  const clock = document.querySelector('.clock');
  if (clock) clock.textContent = report.clock_text;
  for (const reading of report.lights) {
    for (const element of document.querySelectorAll<HTMLElement>(`[data-light="${reading.light}"]`)) {
      element.dataset.state = reading.state;
    }
  }
}

async function frame(): Promise<void> {
  const report = await lights();
  show(report);
  isRunning = report.lights.some((reading) => MOVING.includes(reading.state));
  if (isRunning) requestAnimationFrame(() => void frame());
}

/** Starts the loop where it is not running; asked after each description applied, as an input may start playing. */
export function watchLights(): void {
  if (isRunning) return;
  isRunning = true;
  requestAnimationFrame(() => void frame());
}
