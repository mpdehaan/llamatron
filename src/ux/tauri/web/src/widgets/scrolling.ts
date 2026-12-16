// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
// How an area that scrolls inside its own box is scrolled: how far is the page's own, never Rust's, and scrolling
// never changes a value. The cursor's element is brought into view when the cursor moves, past what stays in place at
// the area's top and left (its scroll padding); a scroll arrow moves its box's area by whole rows, a chevron a row of
// tabs by a tab, and a row of columns by a whole column.
import { useLayoutEffect, useRef } from 'preact/hooks';
import type { UiTargetId } from '../generated/descriptions';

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

/** Scroll an area the least that shows the whole of one element inside it, inside its borders, by whole pixels. */
export function keepInView(area: HTMLElement, element: HTMLElement): void {
  const style = getComputedStyle(area);
  const box = area.getBoundingClientRect();
  const place = element.getBoundingClientRect();
  const top = box.top + padding(style.borderTopWidth) + padding(style.scrollPaddingTop);
  const bottom = box.bottom - padding(style.borderBottomWidth);
  const left = box.left + padding(style.scrollPaddingLeft);
  if (place.top < top) {
    area.scrollTop -= Math.ceil(top - place.top);
  } else if (place.bottom > bottom) {
    area.scrollTop += Math.ceil(place.bottom - bottom);
  }
  if (place.left < left) {
    area.scrollLeft -= left - place.left;
  } else if (place.right > box.right) {
    area.scrollLeft += place.right - box.right;
  }
}

/** The reference for an area that scrolls inside its box, which brings the cursor's element into view whenever the
 * cursor moves. */
export function useCursorInView(cursor: UiTargetId | null) {
  const area = useRef<HTMLDivElement>(null);
  useLayoutEffect(() => {
    const element = area.current?.querySelector<HTMLElement>(`[data-target="${cursor}"]`);
    if (area.current && element) {
      keepInView(area.current, element);
    }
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
  if (!chevron || !strip) {
    return false;
  }
  const box = strip.getBoundingClientRect();
  const tabs = [...strip.children] as HTMLElement[];
  const past =
    Number(chevron.dataset.scrollTabs) > 0
      ? tabs.find((tab) => tab.getBoundingClientRect().right > box.right + 1)
      : tabs.reverse().find((tab) => tab.getBoundingClientRect().left < box.left - 1);
  if (past) {
    keepInView(strip, past);
  }
  markTabEnds(strip);
  return true;
}

/** The class of a row of columns, whose columns move in blocks. */
export const COLUMN_ROW = 'column-row';
/** A little room for the engine's fractions of a pixel, in pixels. */
const ROUNDING = 1;

/** Show the run of whole columns of a row that fits its area: from a first column where one is given; else from the
 * first shown before, where the cursor's column is in that run, or else the run that reaches the cursor's column
 * from as far left as fits, as the tracker's does. Every other column is hidden whole, and each end of the row with
 * columns past it is marked. */
export function fitColumns(area: HTMLElement, first: number | null): void {
  const columns = [...area.children] as HTMLElement[];
  if (columns.length === 0) {
    return;
  }
  for (const column of columns) {
    column.hidden = false;
  }
  const gap = padding(getComputedStyle(area).columnGap);
  const widths = columns.map((column) => column.getBoundingClientRect().width);
  const fits = (start: number, end: number) =>
    widths.slice(start, end + 1).reduce((sum, width) => sum + width, 0) + gap * (end - start) <=
    area.clientWidth + ROUNDING;
  const lastFrom = (start: number) => {
    let end = start;
    while (end + 1 < columns.length && fits(start, end + 1)) {
      end += 1;
    }
    return end;
  };
  const cursor = columns.findIndex((column) => column.querySelector('.cursor'));
  let start = Math.min(Math.max(first ?? Number(area.dataset.firstColumn ?? 0), 0), columns.length - 1);
  if (first === null && cursor >= 0 && (cursor < start || cursor > lastFrom(start))) {
    start = cursor;
    while (start > 0 && fits(start - 1, cursor)) {
      start -= 1;
    }
  }
  const end = lastFrom(start);
  columns.forEach((column, at) => (column.hidden = at < start || at > end));
  area.dataset.firstColumn = String(start);
  area.parentElement?.toggleAttribute(MORE_BEFORE, start > 0);
  area.parentElement?.toggleAttribute(MORE_AFTER, end < columns.length - 1);
}

/** Move a row of columns by one column at its chevron's end; false where the element is no such chevron. */
export function scrollColumnsByChevron(element: Element): boolean {
  const chevron = element.closest<HTMLElement>('[data-scroll-columns]');
  const area = chevron?.closest(`.${COLUMN_ROW}`)?.querySelector<HTMLElement>('.columns');
  if (!chevron || !area) {
    return false;
  }
  fitColumns(area, Number(area.dataset.firstColumn ?? 0) + Number(chevron.dataset.scrollColumns));
  return true;
}

/** The class of what holds an area that scrolls and the text arrows beside it, and its mark where the area holds more
 * than it shows, which shows the arrows. */
export const SCROLLED_BY_ARROWS = 'scrolled-by-arrows';
const OVERFLOWS = 'data-overflows';
/** The class of what holds a details page's tab box and its arrows. */
export const TAB_FRAME = 'tab-frame';

/** Scroll the area beside an arrow by the arrow's rows, a row being a line of its text; false where the element is no
 * scroll arrow. */
export function scrollByArrow(element: Element): boolean {
  const arrow = element.closest<HTMLElement>('[data-scroll-rows]');
  const area = arrow?.closest(`.${SCROLLED_BY_ARROWS}`)?.querySelector<HTMLElement>(`:scope > .${SCROLL_AREA}`);
  if (!arrow || !area) {
    return false;
  }
  const row = padding(getComputedStyle(area).lineHeight);
  area.scrollTop += Number(arrow.dataset.scrollRows) * row;
  return true;
}

/** The height of a line of an area's text: its drawing's, where it holds one, whose lines its rows are. */
export function lineOf(area: HTMLElement): number {
  const text = area.querySelector<HTMLElement>('.character-grid') ?? area;
  return padding(getComputedStyle(text).lineHeight);
}

/** An area that holds more than it shows ended on a whole line of its text, so that no row shows cut in half: as tall
 * as the whole lines its holder has room for, or as tall as its holder where it holds no more than it shows. */
function endOnWholeLine(holder: HTMLElement, area: HTMLElement): void {
  area.style.maxHeight = '';
  const style = getComputedStyle(area);
  const line = lineOf(area);
  if (line === 0 || area.scrollHeight <= area.clientHeight + 1) {
    return;
  }
  const pads = padding(style.paddingTop) + padding(style.paddingBottom);
  const lines = Math.floor((holder.clientHeight - pads) / line);
  const isPaddingInside = style.boxSizing === 'border-box';
  area.style.maxHeight = `${(isPaddingInside ? pads : 0) + lines * line}px`;
}

/** The reference for what holds an area that scrolls and its arrows, marked whenever it is drawn or changes size with
 * whether the area holds more than it shows, the area ending on a whole line. */
export function useOverflowMark() {
  const holder = useRef<HTMLDivElement>(null);
  useLayoutEffect(() => {
    const held = holder.current;
    const area = held?.querySelector<HTMLElement>(`:scope > .${SCROLL_AREA}`);
    const mark = () => {
      if (held && area) {
        endOnWholeLine(held, area);
      }
      held?.toggleAttribute(OVERFLOWS, !!area && area.scrollHeight > area.clientHeight + 1);
    };
    mark();
    const room = held?.parentElement;
    if (!area || !room) {
      return;
    }
    const sizes = new ResizeObserver(mark);
    sizes.observe(room);
    return () => {
      sizes.disconnect();
    };
  });
  return holder;
}
