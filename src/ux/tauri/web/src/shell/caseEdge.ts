// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
// Finds the button of the top bar or of the context bar that a press at the edge of the window is next to, on the case
// round the glass or on the strip of the bar between the case and its buttons, so that a pointer pushed to the edge of
// the screen presses it.
import { CONTEXT_BAR, TOP_BAR, WINDOW_GLASS } from '../classNames';

/** The element that has the glass in it, whose padding is the case. */
const CASE = `:has(> .${WINDOW_GLASS})`;

type Sides = { left: number; right: number; top: number; bottom: number };

function barBeside(y: number): Element | null {
  const [top, foot] = [TOP_BAR, CONTEXT_BAR].map((bar) => document.querySelector(`.${bar}`));
  if (top && y < top.getBoundingClientRect().bottom) {
    return top;
  }
  return foot && y >= foot.getBoundingClientRect().top ? foot : null;
}

/** The part of a bar that its buttons are in, inside its padding and the line on its side toward the page. */
function buttonRoom(bar: Element): Sides {
  const box = bar.getBoundingClientRect();
  const style = getComputedStyle(bar);
  const room = (side: string) => Number.parseFloat(style.getPropertyValue(side));
  return {
    left: box.left + room('padding-left'),
    right: box.right - room('padding-right'),
    top: box.top + room('border-top-width') + room('padding-top'),
    bottom: box.bottom - room('border-bottom-width') - room('padding-bottom'),
  };
}

/** Whether a point of a bar is between its buttons and the case, rather than between two buttons or on its side toward
 * the page. */
function isTowardCase(bar: Element, x: number, y: number): boolean {
  const room = buttonRoom(bar);
  const isPastRow = bar.matches(`.${TOP_BAR}`) ? y < room.top : y >= room.bottom;
  return isPastRow || x < room.left || x >= room.right;
}

/** Whether a press is at the edge of the window, on the case or on the strip of a bar between the case and the bar's
 * buttons. */
export function isAtWindowEdge(element: Element, x: number, y: number): boolean {
  const isBar = element.matches(`.${TOP_BAR}, .${CONTEXT_BAR}`);
  return element.matches(CASE) || (isBar && isTowardCase(element, x, y));
}

/** The coordinate limited to the pixels from a start up to an end. */
function limitedTo(at: number, start: number, end: number): number {
  return Math.max(start, Math.min(at, end - 1));
}

/** What the bar beside a point at the edge of the window shows at the place nearest to the point; null beside the
 * page. */
export function elementBesideEdge(x: number, y: number): Element | null {
  const bar = barBeside(y);
  if (!bar) {
    return null;
  }
  const { left, right, top, bottom } = buttonRoom(bar);
  return document.elementFromPoint(limitedTo(x, left, right), limitedTo(y, top, bottom));
}
