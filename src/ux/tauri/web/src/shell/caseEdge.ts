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

/** The bar level with a height, the top bar over the glass too; null under both bars. */
function barBeside(y: number): Element | null {
  const bars = [TOP_BAR, CONTEXT_BAR].map((bar) => document.querySelector(`.${bar}`));
  return bars.find((bar) => bar && y < bar.getBoundingClientRect().bottom) ?? null;
}

/** The part of a bar that its buttons are in, inside its padding and the line under it. */
function buttonRoom(bar: Element): Sides {
  const box = bar.getBoundingClientRect();
  const style = getComputedStyle(bar);
  const room = (side: string) => Number.parseFloat(style.getPropertyValue(side));
  return {
    left: box.left + room('padding-left'),
    right: box.right - room('padding-right'),
    top: box.top + room('padding-top'),
    bottom: box.bottom - room('border-bottom-width') - room('padding-bottom'),
  };
}

/** Whether a point of a bar is between its buttons and the case, which is over the top bar and at the ends of both. */
function isTowardCase(bar: Element, x: number, y: number): boolean {
  const room = buttonRoom(bar);
  const isOverButtons = bar.matches(`.${TOP_BAR}`) && y < room.top;
  return isOverButtons || x < room.left || x >= room.right;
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
