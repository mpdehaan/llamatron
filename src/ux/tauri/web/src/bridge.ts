// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
// The only file that calls Rust: the four calls, the descriptions Rust sends unasked, and the test door's steps and
// answers. A description gives only what changed since the one before it, so where one arrives after a newer one, it is
// dropped and the whole window is asked for.
import { invoke } from '@tauri-apps/api/core';
import { listen } from '@tauri-apps/api/event';
import {
  type UiLightReport,
  type UiUserInput,
  UiUserInputKinds,
  type UiWindowDescription,
} from './generated/descriptions';

export type Apply = (description: UiWindowDescription) => void;

let lastApplied = 0;
let apply: Apply = () => {};
let forgetPictures: () => void = () => {};
/** The whole window asked for and not answered yet, which every description that arrives late meanwhile waits for. */
let wholeAsked: Promise<void> | null = null;

/** Asks for the whole window, unless it is asked for already, and applies it. It is asked for again only where a newer
 * description arrived before the answer, which another input from outside the page alone can bring about. */
function describeWhole(): Promise<void> {
  wholeAsked ??= invoke<UiWindowDescription>('describe_whole')
    .finally(() => {
      wholeAsked = null;
    })
    .then((description) => {
      forgetPictures();
      return receive(description);
    });
  return wholeAsked;
}

/** Applies a description at once, or the whole window where a newer description is applied already. */
async function receive(description: UiWindowDescription): Promise<void> {
  if (description.revision <= lastApplied) {
    await describeWhole();
    return;
  }
  lastApplied = description.revision;
  apply(description);
}

/** Asks for the whole window once Rust's own descriptions can arrive, and applies every description from then on: each
 * answer to an input, and each description sent unasked when something outside the page changed the window (a menu item
 * chosen, a file dropped). */
export async function connect(applyDescription: Apply, forgetPicturesShown: () => void): Promise<void> {
  apply = applyDescription;
  forgetPictures = forgetPicturesShown;
  await listen<string>('description', (event) => {
    void receive(JSON.parse(event.payload) as UiWindowDescription);
  });
  await describeWhole();
}

/** How many texts typed into a box were sent and are not answered yet. */
let waitingTexts = 0;

/** Whether a text was typed after the input whose answer is being applied. */
export function hasLaterText(): boolean {
  return waitingTexts > 0;
}

/** Sends an input; resolves when its answer has been applied, at the time it was. */
export async function perform(input: UiUserInput): Promise<number> {
  const texts = input.kind === UiUserInputKinds.Text ? 1 : 0;
  waitingTexts += texts;
  const answer = invoke<UiWindowDescription>('perform', { input }).finally(() => {
    waitingTexts -= texts;
  });
  await receive(await answer);
  return performance.now();
}

/** When the last input's answer was applied, for the test door's timing. */
export let lastAnswer: Promise<number> = Promise.resolve(0);

export function send(input: UiUserInput): void {
  lastAnswer = perform(input);
}

/** Asks for the window's description again and applies it, as after the drawing scrolled between inputs. */
export async function describeAgain(): Promise<void> {
  await receive(await invoke<UiWindowDescription>('describe'));
}

export function lights(): Promise<UiLightReport> {
  return invoke<UiLightReport>('lights');
}

/** Runs each step the test door sends and gives back its answer; only a build with the door sends any. */
export function onDoorStep(run: (step: string) => Promise<string>): Promise<unknown> {
  return listen<string>('door-step', (event) => {
    void run(event.payload).then((text) => invoke('door_answer', { text }));
  });
}
