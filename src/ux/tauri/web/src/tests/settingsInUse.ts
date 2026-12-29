// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
// Every gauge and every switch of the page shown used as a person uses it, by the pointer where the page draws it and by
// the keys, each change taken back; what is found wrong on the way.
import { lastAnswer } from '../bridge';
import { GAUGE, TOGGLE } from '../classNames';
import { shownGlass } from '../shell/shownGlass';
import { HALF } from '../widgets/sheet';
import { PANEL_GROUP } from '../widgets/PartPanel';
import { clickOn, pointer, pressKey } from './inputs';
import { painted, words } from './reading';

/** Where a gauge is dragged to, one place after the other, from where, and where a switch is clicked, as shares of its
 * width. */
const DRAGGED_TO = { high: 0.85, low: 0.15 };
const MIDDLE: [number, number] = [HALF, HALF];
/** The keys that step a value up and back down, and the one that takes a change back. */
const STEPS = [']', '['];
const UNDO = 'Control+z';

/** A gauge or a switch, by the target of its field, which a page drawn again does not change. */
type Used = { target: string; label: string; isGauge: boolean };

/** Every gauge and switch on the glass. */
function settings(): Used[] {
  const shown = [...(shownGlass()?.querySelectorAll<HTMLElement>(`.${GAUGE}, .${TOGGLE}`) ?? [])];
  return shown.flatMap((element) => {
    const target = element.closest('[data-target]')?.getAttribute('data-target');
    const row = element.closest('.field, .table-row');
    const label = row?.querySelector('.label')?.textContent ?? words(row) ?? '';
    return target ? [{ target, label, isGauge: element.classList.contains(GAUGE) }] : [];
  });
}

/** What a person presses of a setting. */
function pressedOf({ target, isGauge }: Used): HTMLElement | null {
  const place = `[data-target="${target}"]`;
  return shownGlass()?.querySelector<HTMLElement>(isGauge ? `.${GAUGE}${place}` : `${place} .${TOGGLE}`) ?? null;
}

/** What a setting shows: a gauge's segments and its value, or whether a switch is on. */
function shownOf(used: Used): string {
  const pressed = pressedOf(used);
  const text = pressed?.parentElement?.textContent ?? '';
  return `${pressed?.className} ${pressed?.getAttribute('style')} ${text}`;
}

const allShown = () => settings().map((used) => `${used.label}: ${shownOf(used)}`);

/** Drags along a setting from one share of its width to another, or clicks where the two are one, on what the page shows
 * there: false where that is another thing. */
async function press(used: Used, [from, to]: [number, number]): Promise<boolean> {
  const element = pressedOf(used);
  element?.scrollIntoView({ block: 'nearest', inline: 'nearest' });
  if (!element) {
    return false;
  }
  const { left, top, width, height } = element.getBoundingClientRect();
  const at = (share: number): [number, number] => [left + width * share, top + height * HALF];
  const under = document.elementFromPoint(...at(from));
  if (!under || !element.contains(under)) {
    return false;
  }
  pointer('pointerdown', under, ...at(from));
  // A gauge moves from where the pointer's first move left it.
  for (const share of from === to ? [] : [from, to]) {
    pointer('pointermove', under, ...at(share));
    await painted();
    await lastAnswer;
  }
  pointer('pointerup', under, ...at(to));
  await lastAnswer;
  return true;
}

/** One setting used in each way it takes, what it shows after each, and what is wrong; then its changes taken back. */
async function use(used: Used): Promise<string[]> {
  const before = allShown();
  const shown = [shownOf(used)];
  const problems: string[] = [];
  const { high, low } = DRAGGED_TO;
  const drags: [number, number][] = [
    [HALF, high],
    [high, low],
  ];
  for (const drag of used.isGauge ? drags : [MIDDLE, MIDDLE]) {
    if (!(await press(used, drag))) {
      problems.push(`${used.label} cannot be pressed at ${drag[0]}`);
    }
    shown.push(shownOf(used));
  }
  if (shown.at(-1) === shown.at(-1 - 1)) {
    problems.push(`the pointer on ${used.label} changes nothing: ${shown.join(' / ')}`);
  }
  // Each press of the pointer is an undo step, and so are the steps of a gauge by the keys, together.
  const undoSteps = [...shown];
  for (const key of used.isGauge ? STEPS : []) {
    pressKey(key);
    await lastAnswer;
    shown.push(shownOf(used));
    if (shown.at(-1) === shown.at(-1 - 1)) {
      problems.push(`${key} on ${used.label} changes nothing: ${shown.join(' / ')}`);
    }
  }
  undoSteps.push(shownOf(used));
  const changes = undoSteps.filter((value, at) => at > 0 && value !== undoSteps[at - 1]).length;
  for (let change = 0; change < changes; change += 1) {
    pressKey(UNDO);
    await lastAnswer;
  }
  const after = allShown();
  if (after.join() !== before.join()) {
    const differing = after.filter((each) => !before.includes(each));
    problems.push(`undo after ${used.label} leaves ${differing.join(', ')}`);
  }
  return problems;
}

/** Whether the page shows a setting now, and not among those past the end of a row of columns. */
const isShown = (used: Used) => pressedOf(used)?.closest('[hidden]') === null;

/** Every gauge and switch of the page used, one after the other, those past the end of a panel after a click on the
 * name of their group: what is wrong. */
export async function useSettings(): Promise<string[]> {
  const problems: string[] = [];
  const left = new Set(settings());
  // Each looked for just before its use, since the cursor on one may have the panel show other groups.
  const useShown = async () => {
    for (const used of left) {
      if (isShown(used)) {
        left.delete(used);
        problems.push(...(await use(used)));
      }
    }
  };
  await useShown();
  for (const name of shownGlass()?.querySelectorAll(`.${PANEL_GROUP}`) ?? []) {
    clickOn(name);
    await lastAnswer;
    await painted();
    await useShown();
  }
  problems.push(...[...left].map(({ label }) => `no click shows ${label}`));
  return problems;
}
