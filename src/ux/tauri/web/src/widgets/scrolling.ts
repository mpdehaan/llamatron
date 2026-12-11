// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
// How an area that scrolls inside its own box is scrolled: how far is the page's own, never Rust's, and scrolling
// never changes a value. The cursor's element is brought into view when the cursor moves, past what stays in place at
// the area's top and left (its scroll padding); a scroll arrow moves its box's area by whole rows, and a chevron a
// row of tabs by a tab.
import { useLayoutEffect, useRef } from 'preact/hooks';
import type { TargetId } from '../generated/descriptions';

/** The classes of a box with scroll arrows and of an area that scrolls inside its own box. */
export const SCROLL_BOX = 'scroll-box';
export const SCROLL_AREA = 'scroll-area';
/** The class of a row of tabs, and its marks of more tabs past either end. */
export const TAB_ROW = 'tab-row';
const MORE_BEFORE = 'data-more-before';
const MORE_AFTER = 'data-more-after';

function padding(value: string): number {
  return Number.parseFloat(value) || 0;
}

/** Scroll an area the least that shows the whole of one element inside it. */
export function keepInView(area: HTMLElement, element: HTMLElement): void {
  const style = getComputedStyle(area);
  const box = area.getBoundingClientRect();
  const place = element.getBoundingClientRect();
  const top = box.top + padding(style.scrollPaddingTop);
  const left = box.left + padding(style.scrollPaddingLeft);
  if (place.top < top) area.scrollTop -= top - place.top;
  else if (place.bottom > box.bottom) area.scrollTop += place.bottom - box.bottom;
  if (place.left < left) area.scrollLeft -= left - place.left;
  else if (place.right > box.right) area.scrollLeft += place.right - box.right;
}

/** The reference for an area that scrolls inside its box, which brings the cursor's element into view whenever the
 * cursor moves. */
export function useCursorInView(cursor: TargetId | null) {
  const area = useRef<HTMLDivElement>(null);
  useLayoutEffect(() => {
    const element = area.current?.querySelector<HTMLElement>(`[data-target="${cursor}"]`);
    if (area.current && element) keepInView(area.current, element);
  }, [cursor]);
  return area;
}

/** Mark on a row of tabs whether more tabs lie past each end of the strip that scrolls inside it. */
export function markTabEnds(strip: HTMLElement): void {
  const row = strip.parentElement;
  row?.toggleAttribute(MORE_BEFORE, strip.scrollLeft > 0);
  row?.toggleAttribute(MORE_AFTER, strip.scrollLeft + strip.clientWidth < strip.scrollWidth - 1);
}

/** Scroll a row of tabs by its chevron until the next tab past that end is in view; false where the element is no
 * chevron. */
export function scrollTabsByChevron(element: Element): boolean {
  const chevron = element.closest<HTMLElement>('[data-scroll-tabs]');
  const strip = chevron?.closest(`.${TAB_ROW}`)?.querySelector<HTMLElement>('nav');
  if (!chevron || !strip) return false;
  const box = strip.getBoundingClientRect();
  const tabs = [...strip.children] as HTMLElement[];
  const past =
    Number(chevron.dataset.scrollTabs) > 0
      ? tabs.find((tab) => tab.getBoundingClientRect().right > box.right + 1)
      : tabs.reverse().find((tab) => tab.getBoundingClientRect().left < box.left - 1);
  if (past) keepInView(strip, past);
  markTabEnds(strip);
  return true;
}

/** Scroll the area of the box an arrow stands in by the arrow's rows; false where the element is no scroll arrow. */
export function scrollByArrow(element: Element): boolean {
  const arrow = element.closest<HTMLElement>('[data-scroll-rows]');
  const area = arrow?.closest(`.${SCROLL_BOX}`)?.querySelector<HTMLElement>(`.${SCROLL_AREA}`);
  if (!arrow || !area) return false;
  const row = area.firstElementChild?.getBoundingClientRect().height ?? 0;
  area.scrollTop += Number(arrow.dataset.scrollRows) * row;
  return true;
}
