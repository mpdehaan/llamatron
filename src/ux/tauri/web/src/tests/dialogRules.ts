// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
// Layout rule 64, for each dialog and each window of settings that is open: it shows what it contains. Something between
// its title and its buttons is in view, and an area that scrolls shows its first lines at least. It is checked after each
// step of a tour, so that it applies to every dialog that any tour opens, at each size of the window.
import { SUBWINDOW } from '../classNames';
import { SUBWINDOW_HEAD, UNSEEN_TAB } from '../shell/Subwindow';
import { SCROLL_AREA, holdsMoreDown } from '../widgets/scrolling';
import { isInside, placeInView } from './layoutRules';

/** The fewest lines that an area that scrolls in a dialog shows of a content that has more. */
const LEAST_LINES_SHOWN = 3;
/** What a dialog draws that is not text. */
const DRAWN_THINGS = 'canvas, svg, input, textarea';
/** The parts of a dialog over and under its content. */
const ROUND_CONTENT = `.${SUBWINDOW_HEAD}, .button-bar`;
const PLACED_BY_ITS_EDGES = ['absolute', 'fixed'];

/** What was wrong with the dialogs seen since this was last asked. */
const found = new Set<string>();

function inside(dialog: HTMLElement): HTMLElement[] {
  return [...dialog.querySelectorAll<HTMLElement>('*')];
}

/** What a person reads or looks at in a dialog's content. */
function drawnIn(dialog: HTMLElement): HTMLElement[] {
  const parts = [...dialog.children].filter((part) => !part.matches(ROUND_CONTENT));
  return inside(dialog).filter((element) => {
    const isText = element.childElementCount === 0 && element.textContent.trim() !== '';
    const isContent = parts.some((part) => part.contains(element)) && element.closest(`.${UNSEEN_TAB}`) === null;
    return isContent && (isText || element.matches(DRAWN_THINGS));
  });
}

function isInView(element: HTMLElement, dialog: HTMLElement): boolean {
  const place = placeInView(element);
  return place.width > 0 && place.height > 0 && isInside(place, dialog.getBoundingClientRect());
}

/** Whether an area that contains more than it shows is less than its first lines tall. */
function isSquashed(area: HTMLElement): boolean {
  const line = Number.parseFloat(getComputedStyle(area).lineHeight) || 0;
  return holdsMoreDown(area) && area.clientHeight < Math.min(area.scrollHeight, LEAST_LINES_SHOWN * line);
}

/** Whether a length of an element is a share of the box around it, as the style sheet says it. */
function isShare(element: HTMLElement, property: 'height' | 'flex-basis'): boolean {
  return String(element.computedStyleMap().get(property)).includes('%');
}

function isHeightShareOfParent(element: HTMLElement): boolean {
  const { parentElement: parent } = element;
  if (!parent || PLACED_BY_ITS_EDGES.includes(getComputedStyle(element).position)) {
    return false;
  }
  const { display, flexDirection } = getComputedStyle(parent);
  const isInColumn = display === 'flex' && flexDirection === 'column';
  return isShare(element, 'height') || (isInColumn && isShare(element, 'flex-basis'));
}

/** Whether a dialog has a height of its own, whatever it contains. */
function hasOwnHeight(dialog: HTMLElement): boolean {
  return /px|%/u.test(String(dialog.computedStyleMap().get('height')));
}

/** What in the layout of a dialog as tall as its content can leave that content with no height. The versions of WebKit
 * differ in this, and the one that the tours run in is not the one that the program's window uses, which is why the
 * layout is checked beside what it came to. */
function unsafeHeights(dialog: HTMLElement): string[] {
  if (hasOwnHeight(dialog)) {
    return [];
  }
  const shares = inside(dialog).filter((element) => element.childElementCount > 0 && isHeightShareOfParent(element));
  const isPlacedByItsEdges = PLACED_BY_ITS_EDGES.includes(getComputedStyle(dialog).position);
  return [
    ...(isPlacedByItsEdges ? ['is as tall as its content and placed by its edges'] : []),
    ...shares.map((element) => `is as tall as its content, and "${element.className}" in it is a share of that`),
  ];
}

function faultsOf(dialog: HTMLElement): string[] {
  const squashed = [...dialog.querySelectorAll<HTMLElement>(`.${SCROLL_AREA}`)].filter(isSquashed);
  return [
    ...(drawnIn(dialog).some((element) => isInView(element, dialog)) ? [] : ['shows nothing but its title']),
    ...squashed.map((area) => `shows ${area.clientHeight} of the ${area.scrollHeight} pixels of "${area.className}"`),
    ...unsafeHeights(dialog),
  ];
}

/** Checks each dialog open now. */
export function checkOpenDialogs(): void {
  for (const dialog of document.querySelectorAll<HTMLElement>(`.${SUBWINDOW}`)) {
    const title = dialog.querySelector(`.${SUBWINDOW_HEAD}`)?.textContent;
    faultsOf(dialog).forEach((fault) => found.add(`64: the dialog "${title}" ${fault}`));
  }
}

/** What was wrong with each dialog checked since this was last asked. */
export function dialogFaults(): string[] {
  const faults = [...found];
  found.clear();
  return faults;
}
