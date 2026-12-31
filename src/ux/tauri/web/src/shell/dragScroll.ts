// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
// A row of whole items scrolled while a thing is dragged over the chevron at one of its ends: by one item at once, then
// by one more after each pause, until the pointer leaves the chevron or the row has no more items that way.
import { scrollByChevron } from '../widgets/scrolling';
import { DRAG_BLOCK } from './DragBlock';

const PAUSE_MILLISECONDS = 400;

let pause: ReturnType<typeof setTimeout> | null = null;
let pointer = { x: 0, y: 0 };

/** A drag that changes a value, such as a gauge's, has no block and scrolls nothing. */
function isThingDragged(): boolean {
  return document.querySelector(`.${DRAG_BLOCK}`) !== null;
}

function scrollAgain(): void {
  pause = null;
  const under = document.elementFromPoint(pointer.x, pointer.y);
  if (under && isThingDragged() && scrollByChevron(under)) {
    pause = setTimeout(scrollAgain, PAUSE_MILLISECONDS);
  }
}

export function scrollAtPointer(event: PointerEvent): void {
  pointer = { x: event.clientX, y: event.clientY };
  if (pause === null) {
    scrollAgain();
  }
}

export function stopScrolling(): void {
  if (pause !== null) {
    clearTimeout(pause);
    pause = null;
  }
}
