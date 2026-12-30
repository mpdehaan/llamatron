// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
// The screen-rate loop, outside the toolkit for speed: while anything plays or blinks, it asks Rust for the lights once
// a frame and moves the clock and each light's element directly, from a table of each light's elements made again
// where they may have been drawn again, writing only what changed since the last frame; and it moves each play head to where the
// report places it, where playback stands at that moment, so that the line moves each frame by the time gone by: the
// pattern's to the dot across its drawing; on Arrange, by the share of a scene or a clip its light's reading says has
// played, the line across a scene's header, the line across a clip once a pass, and a clip's box a pass, written once
// a pass; the time in each scene's header, once a second while the scene plays; what sounds now on the pictures of an
// instrument's parts; and the bars of the levels of its audio inputs. Where the
// report says that what the page shows changed, as where its drawing scrolled to follow the play head or a picture
// arrived, it asks for the description again first.
import { describeAgain, lights } from './bridge';
import { CLOCK, CLOCK_TIME, CLOCK_WHAT, SCENE_TIME } from './classNames';
import type { UiClock, UiLightReport, UiLightState } from './generated/descriptions';
import { INPUT_LEVEL_ATTRIBUTE } from './widgets/FieldRow';
import { moveCanvases } from './widgets/partCanvases';
import {
  OVERVIEW_PLAY_HEAD,
  PASSED_TOKEN,
  PASSES_ATTRIBUTE,
  PASSES_CLASS,
  PLAY_HEAD_CLASS,
  PLAY_HEAD_DOT_TOKEN,
  PLAY_HEAD_LIGHT_ATTRIBUTE,
  PLAY_HEAD_SHARE_TOKEN,
  STEPS_PLAY_HEAD,
  type UiDrawingPlayHead,
} from './widgets/PlayHead';

/** The attribute naming the light an element shows. */
const LIGHT_ATTRIBUTE = 'data-light';
/** The style sheet's token of the segment after the last one lit in a level's bar. */
const LIT_TO_TOKEN = '--lit-to';

let isRunning = false;
/** Whether the loop was asked for since its last report, which may be of before what was asked, so that it goes on. */
let isAskedAgain = false;
/** Whether what was drawn since the table was made may have drawn the lights again. */
let isTableOld = true;
/** A part of a box on Arrange that shows how much of it has played: its element, the passes it plays, and whether it
 * is the passes' boxes, with how many it last filled. */
interface UiPlayedPart {
  element: HTMLElement;
  passes: number;
  isPasses: boolean;
  filled: number | null;
}
/** Each light's elements on the page and the parts of its box that show how much has played, the time in each scene's
 * header by the scene's light, the drawings' play heads, the bars of the audio inputs' levels by the input, and the
 * clock with its two lines, the time and what plays; and the state each light was last given. */
let elements = new Map<number, HTMLElement[]>();
let playedParts = new Map<number, UiPlayedPart[]>();
let drawingPlayHeads: HTMLElement[] = [];
let overviewPlayHeads: HTMLElement[] = [];
let inputLevels = new Map<number, HTMLElement[]>();
let sceneTimes = new Map<number, Element>();
let clock: HTMLElement | null = null;
let clockTime: HTMLElement | null = null;
let clockWhat: HTMLElement | null = null;
let lastStates = new Map<number, UiLightState>();

/** The elements with an attribute whose value is a number, such as the light each shows, by that number. */
function byNumber(attribute: string): Map<number, HTMLElement[]> {
  const found = new Map<number, HTMLElement[]>();
  for (const element of document.querySelectorAll<HTMLElement>(`[${attribute}]`)) {
    const number = Number(element.getAttribute(attribute));
    found.set(number, [...(found.get(number) ?? []), element]);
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
  elements = byNumber(LIGHT_ATTRIBUTE);
  const part = (element: HTMLElement): UiPlayedPart => ({
    element,
    passes: Number(element.getAttribute(PASSES_ATTRIBUTE)),
    isPasses: element.classList.contains(PASSES_CLASS),
    filled: null,
  });
  const parts = [...byNumber(PLAY_HEAD_LIGHT_ATTRIBUTE)];
  playedParts = new Map(parts.map(([light, elements]) => [light, elements.map(part)]));
  const linesOver = ({ part }: UiDrawingPlayHead) => [
    ...document.querySelectorAll<HTMLElement>(`.${PLAY_HEAD_CLASS}.${part}`),
  ];
  drawingPlayHeads = linesOver(STEPS_PLAY_HEAD);
  overviewPlayHeads = linesOver(OVERVIEW_PLAY_HEAD);
  inputLevels = byNumber(INPUT_LEVEL_ATTRIBUTE);
  const times = [...document.querySelectorAll(`.${SCENE_TIME}`)];
  sceneTimes = new Map(
    times.map((time) => [Number(time.closest(`[${LIGHT_ATTRIBUTE}]`)?.getAttribute(LIGHT_ATTRIBUTE)), time]),
  );
  clock = document.querySelector(`.${CLOCK}`);
  clockTime = document.querySelector(`.${CLOCK_TIME}`);
  clockWhat = document.querySelector(`.${CLOCK_WHAT}`);
  lastStates = new Map();
}

/** A text shown in an element, left alone where it shows it already. */
function showText(element: Element | null | undefined, text: string): void {
  if (element && element.textContent !== text) {
    element.textContent = text;
  }
}

/** The clock as Rust reports it, its words under the pointer over its whole box. */
function showClock(shown: UiClock): void {
  showText(clockTime, shown.time_text);
  showText(clockWhat, shown.what_text);
  if (clock && clock.title !== shown.hint) {
    clock.title = shown.hint;
  }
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

/** A part of a box shown as so much of the box has played, none while it does not play: its passes' boxes filled up to
 * the one that plays, written only as another begins; its line where the pass that plays is. */
function showPlayed(part: UiPlayedPart, share: number | null): void {
  if (!part.isPasses) {
    const inPass = share === null ? null : (share * part.passes) % 1;
    movePlayHead(part.element, PLAY_HEAD_SHARE_TOKEN, inPass);
    return;
  }
  const filled = share === null ? 0 : Math.min(part.passes, Math.floor(share * part.passes) + 1);
  if (filled !== part.filled) {
    part.filled = filled;
    part.element.style.setProperty(PASSED_TOKEN, String(filled));
  }
}

/** A light's element shown in a state, left alone where it is in it already, as after a page drawn again: to write the
 * same state again would have the browser work out its box's look again. */
function showState(element: HTMLElement, state: UiLightState): void {
  if (element.dataset.state !== state) {
    element.dataset.state = state;
  }
}

function show(report: UiLightReport): void {
  for (const line of drawingPlayHeads) {
    movePlayHead(line, PLAY_HEAD_DOT_TOKEN, report.play_head);
  }
  for (const line of overviewPlayHeads) {
    movePlayHead(line, PLAY_HEAD_DOT_TOKEN, report.overview_play_head);
  }
  moveCanvases(report);
  for (const [input, bars] of inputLevels) {
    for (const bar of bars) {
      bar.style.setProperty(LIT_TO_TOKEN, String(report.input_levels[input] ?? 0));
    }
  }
  showClock(report.clock);
  for (const time of report.scene_times) {
    showText(sceneTimes.get(time.light), time.time_text);
  }
  for (const reading of report.lights) {
    for (const part of playedParts.get(reading.light) ?? []) {
      showPlayed(part, reading.play_head);
    }
    if (lastStates.get(reading.light) === reading.state) {
      continue;
    }
    lastStates.set(reading.light, reading.state);
    for (const element of elements.get(reading.light) ?? []) {
      showState(element, reading.state);
    }
  }
}

/** Shows the lights as Rust reports them now; whether anything goes on moving. */
async function showLights(): Promise<boolean> {
  const report = await lights();
  if (report.is_page_changed) {
    await describeAgain();
  }
  show(report);
  return report.is_moving;
}

/** One frame of the loop, which ends where nothing moves and where a call to Rust fails, the next description
 * starting it again. */
async function frame(): Promise<void> {
  isAskedAgain = false;
  const isMoving = await showLights().catch(() => false);
  isRunning = isMoving || isAskedAgain;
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
    isAskedAgain = true;
    return;
  }
  isRunning = true;
  requestAnimationFrame(() => {
    void frame();
  });
}
