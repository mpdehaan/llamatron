// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
// The only file that calls Rust: the three calls (a description asked again too), the descriptions Rust sends unasked,
// and the test door's steps and answers. A description older than the last applied is dropped.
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

function receive(description: UiWindowDescription): void {
  if (description.revision <= lastApplied) {
    return;
  }
  lastApplied = description.revision;
  apply(description);
}

/** Asks for the whole window once, and applies every description from then on: each answer to an input, and each
 * description sent unasked when something outside the page changed the window (a menu item chosen, a file dropped). */
export async function connect(applyDescription: Apply): Promise<void> {
  apply = applyDescription;
  void listen<string>('description', (event) => {
    receive(JSON.parse(event.payload) as UiWindowDescription);
  });
  receive(await invoke<UiWindowDescription>('describe'));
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
  receive(await answer);
  return performance.now();
}

/** When the last input's answer was applied, for the test door's timing. */
export let lastAnswer: Promise<number> = Promise.resolve(0);

export function send(input: UiUserInput): void {
  lastAnswer = perform(input);
}

/** Asks for the window's description again and applies it, as after the drawing scrolled between inputs. */
export async function describeAgain(): Promise<void> {
  receive(await invoke<UiWindowDescription>('describe'));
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
