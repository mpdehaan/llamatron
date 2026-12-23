// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
// What the tests read of Arrange while a person uses it: what each box shows as the song plays, which boxes the page
// changes over some keys and frames, and whether a press marks its box before it is let go.
import { lastAnswer } from '../bridge';
import { CURSOR, SCENE_TIME } from '../classNames';
import { CLIP_PICTURE } from '../widgets/ClipPicture';
import { BOX_PLAY_HEAD_CLASS, PASSED_TOKEN, PASSES_CLASS } from '../widgets/PlayHead';
import { pointer, pressAll } from './inputs';
import { shownGlass } from '../shell/shownGlass';
import { middle, painted } from './reading';

const GRID = '.arrange-grid';
/** The box of a place on Arrange's grid. */
const BOX = `${GRID} > *`;
/** Everything a change of the page may be, for the engine to report. */
const EVERY_CHANGE = { attributes: true, characterData: true, childList: true, subtree: true };

/** The light of a box: the state it shows, none of a box without one. */
function stateOf(box: Element): string | null {
  const light = box.closest<HTMLElement>('[data-light]') ?? box.querySelector<HTMLElement>('[data-light]');
  return light?.dataset.state ?? null;
}

/** The colors a play button's sign may take besides the ink's, those of the lights, by their names in the tests. */
const SIGN_COLORS = [
  ['Green', '--green-lit'],
  ['Amber', '--amber-dark'],
] as const;

/** The light whose color a play button's sign is in, none where it is in the ink or the box has no button. */
function signColor(box: Element): string | null {
  const sign = box.querySelector('.play-sign');
  if (!sign) {
    return null;
  }
  const color = getComputedStyle(sign).color;
  const probe = box.ownerDocument.createElement('i');
  box.append(probe);
  const isShown = (token: string) => {
    probe.style.color = `var(${token})`;
    return getComputedStyle(probe).color === color;
  };
  const found = SIGN_COLORS.find(([, token]) => isShown(token));
  probe.remove();
  return found?.[0] ?? null;
}

/** Each box of Arrange's grid a drop can land on: its target, its light's state, its name, the light whose color its
 * play sign is in, whether the cursor is on it or a half of it, whether its play head shows, how many of its passes'
 * boxes are filled, whether it draws a picture, and the time in it, none but in a scene's header. */
export function boxesShown(): object[] {
  const boxes = [...(shownGlass()?.querySelectorAll<HTMLElement>(`${GRID} > [data-target]`) ?? [])];
  return boxes.map((box) => ({
    target: Number(box.dataset.target),
    state: stateOf(box),
    name: box.querySelector('.name')?.textContent ?? null,
    sign: signColor(box),
    has_cursor: box.classList.contains(CURSOR) || box.querySelector(`.${CURSOR}`) !== null,
    is_swept: box.querySelector(`.${BOX_PLAY_HEAD_CLASS}[data-shown]`) !== null,
    passed: Number(box.querySelector<HTMLElement>(`.${PASSES_CLASS}`)?.style.getPropertyValue(PASSED_TOKEN) ?? 0),
    has_picture: box.querySelector(`.${CLIP_PICTURE}`) !== null,
    time: box.querySelector(`.${SCENE_TIME}`)?.textContent ?? null,
  }));
}

/** Keys pressed in turn and then so many frames gone by: the targets of the boxes of Arrange the page changed in any
 * way, and how many elements its grid has before and after. */
export async function boxesChanged(keys: string[], frames: number): Promise<object> {
  const grid = shownGlass()?.querySelector(GRID);
  if (!grid) {
    return { error: 'Arrange is not shown' };
  }
  const count = () => grid.querySelectorAll('*').length;
  const before = count();
  const changed = new Set<number>();
  const note = (records: MutationRecord[]) => {
    for (const { target } of records) {
      const element = target instanceof Element ? target : target.parentElement;
      changed.add(Number(element?.closest<HTMLElement>(BOX)?.dataset.target ?? -1));
    }
  };
  const observer = new MutationObserver(note);
  observer.observe(grid, EVERY_CHANGE);
  await pressAll(keys);
  for (let frame = 0; frame < frames; frame += 1) {
    await painted();
  }
  note(observer.takeRecords());
  observer.disconnect();
  return { changed: [...changed], elements_before: before, elements_after: count() };
}

/** The place a target names pressed until the page answers, the pointer never moved, and then let go: whether
 * the cursor was on it before it was let go. */
export async function holdPlace(target: number): Promise<object> {
  const find = () => shownGlass()?.querySelector<HTMLElement>(`[data-target="${target}"]`);
  const place = find();
  if (!place) {
    return { error: `no place is the target ${target}` };
  }
  const [x, y] = middle(place);
  pointer('pointerdown', place, x, y);
  await lastAnswer;
  await painted();
  const pressed = find();
  const isMarked = pressed?.classList.contains(CURSOR) || pressed?.querySelector(`.${CURSOR}`) !== null;
  pointer('pointerup', place, x, y);
  await lastAnswer;
  await painted();
  return { is_marked: isMarked };
}
