// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
// Finds the button of the top bar or of the context bar that a press on the case round the glass is next to, so that a
// pointer pushed to the edge of the screen presses it.
import { CONTEXT_BAR, TOP_BAR, WINDOW_GLASS } from '../classNames';

/** The element that has the glass in it, whose padding is the case. */
const CASE = `:has(> .${WINDOW_GLASS})`;

export function isCase(element: Element): boolean {
  return element.matches(CASE);
}

function barBeside(y: number): Element | null {
  const [top, foot] = [TOP_BAR, CONTEXT_BAR].map((bar) => document.querySelector(`.${bar}`));
  if (top && y < top.getBoundingClientRect().bottom) {
    return top;
  }
  return foot && y >= foot.getBoundingClientRect().top ? foot : null;
}

/** The coordinate limited to the pixels from a start up to an end. */
function limitedTo(at: number, start: number, end: number): number {
  return Math.max(start, Math.min(at, end - 1));
}

/** What the bar beside a point of the case shows at the place nearest to the point; null beside the page. */
export function elementBesideCase(x: number, y: number): Element | null {
  const bar = barBeside(y);
  if (!bar) {
    return null;
  }
  const box = bar.getBoundingClientRect();
  const style = getComputedStyle(bar);
  const room = (side: string) => Number.parseFloat(style.getPropertyValue(side));
  // The line on a bar's side toward the page is outside its buttons' room.
  const start = box.top + room('border-top-width') + room('padding-top');
  const end = box.bottom - room('border-bottom-width') - room('padding-bottom');
  const across = limitedTo(x, box.left + room('padding-left'), box.right - room('padding-right'));
  return document.elementFromPoint(across, limitedTo(y, start, end));
}
