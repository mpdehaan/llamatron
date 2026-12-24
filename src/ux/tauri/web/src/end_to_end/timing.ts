// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
// How long a key takes, from its press to the frame that shows its change.
import { WINDOW_ID } from '../apply';
import { lastAnswer } from '../bridge';
import { HALF } from '../widgets/pictureSide';
import { pressKey } from './inputs';
import { painted } from './reading';

/** The engine's clock has a grain of a whole millisecond, so two callbacks of one frame may read this far apart. */
const SAME_FRAME = 4;

/** The longest wait before a press, so that presses arrive at every phase of the screen's refresh as a person's do. */
const FRAME = 16;

const NINETY_FIFTH = 0.95;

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

function spread(values: number[]): object {
  const sorted = [...values].sort((a, b) => a - b);
  const at = (share: number) => sorted[Math.max(0, Math.ceil(sorted.length * share) - 1)];
  return { median: at(HALF), p95: at(NINETY_FIFTH), slowest: sorted[sorted.length - 1] };
}

/** What the window draws, marks such as the cursor's included. */
const shownText = () => document.getElementById(WINDOW_ID)?.innerHTML ?? '';

export async function press(keys: string[], count: number): Promise<object> {
  const ownWork: number[] = [];
  const whole: number[] = [];
  let paintedFirst = 0;
  let unchanged = 0;
  watchFrames(true);
  for (let index = 0; index < count; index += 1) {
    await new Promise((resolve) => setTimeout(resolve, Math.random() * FRAME));
    const key = keys[index % keys.length] ?? '';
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
