// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
// How an area that scrolls inside its own box is scrolled: how far is the page's own, never Rust's, and scrolling
// never changes a value. The cursor's element is brought into view when the cursor moves, past what stays in place at
// the area's top and left (its scroll padding); a scroll arrow moves its box's area by whole rows, a chevron a row of
// tabs by a tab, a row of columns by a whole column, and an area that scrolls across by the width it shows.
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
    area.scrollLeft -= Math.ceil(left - place.left);
  } else if (place.right > box.right) {
    area.scrollLeft += Math.ceil(place.right - box.right);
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

/** The class of a row of columns, whose columns move in blocks. */
export const COLUMN_ROW = 'column-row';
/** A little room for the engine's fractions of a pixel, in pixels. */
const ROUNDING = 1;
/** The mark on a row's area that it shows a run of whole items, and the item its run starts at. */
const RUN_AREA = 'data-first-shown';
/** The mark on a row's area of the room it had when last fitted, in pixels. */
const FITTED_ROOM = 'data-fitted-room';

/** An item's width in its row, with its margins, such as a tab's before its group and the border it shares with the
 * next. */
function widthInRow(item: HTMLElement): number {
  const style = getComputedStyle(item);
  return item.getBoundingClientRect().width + padding(style.marginLeft) + padding(style.marginRight);
}

/** How far an item's text reaches from its left edge in its row, past its width where it runs on past its box, as a
 * header's line's last field runs on past its column. */
function reachInRow(item: HTMLElement): number {
  const style = getComputedStyle(item);
  return Math.max(widthInRow(item), item.scrollWidth + padding(style.marginLeft));
}

/** Show the run of whole items of a row, a row of tabs or of columns, that fits its area: from
 * a first item where one is given; else from the first shown before, where the kept item (the cursor's, or the tab
 * chosen) is in that run, or else the run that reaches the kept item from as far left as fits, as the tracker's does;
 * and, where the area has grown wider, from earlier where the items before it now fit too. Every other item is hidden
 * whole, never cut at the area's edge, and each end of the row with items past it is marked, which shows its mark. */
export function fitRow(area: HTMLElement, first: number | null, kept: number): void {
  const items = [...area.children] as HTMLElement[];
  if (items.length === 0) {
    return;
  }
  for (const item of items) {
    item.hidden = false;
  }
  const style = getComputedStyle(area);
  const gap = padding(style.columnGap);
  const room = area.clientWidth - padding(style.paddingLeft) - padding(style.paddingRight);
  const widths = items.map(widthInRow);
  const reaches = items.map(reachInRow);
  // A run fits where the text of each of its items, standing after the ones before it, reaches no further than the room.
  const fits = (start: number, end: number) => {
    let left = 0;
    let reach = 0;
    for (let at = start; at <= end; at += 1) {
      reach = Math.max(reach, left + reaches[at]);
      left += widths[at] + gap;
    }
    return reach <= room + ROUNDING;
  };
  const lastFrom = (start: number) => {
    let end = start;
    while (end + 1 < items.length && fits(start, end + 1)) {
      end += 1;
    }
    return end;
  };
  let start = Math.min(Math.max(first ?? Number(area.getAttribute(RUN_AREA) ?? 0), 0), items.length - 1);
  if (first === null && kept >= 0 && (kept < start || kept > lastFrom(start))) {
    start = kept;
    while (start > 0 && fits(start - 1, kept)) {
      start -= 1;
    }
  }
  const end = lastFrom(start);
  // Where the area has grown wider, the items before the run that now fit beside it show too.
  const isWider = room > Number(area.getAttribute(FITTED_ROOM) ?? room);
  while (isWider && start > 0 && fits(start - 1, end)) {
    start -= 1;
  }
  area.setAttribute(FITTED_ROOM, String(room));
  items.forEach((item, at) => (item.hidden = at < start || at > end));
  area.setAttribute(RUN_AREA, String(start));
  area.parentElement?.toggleAttribute(MORE_BEFORE, start > 0);
  area.parentElement?.toggleAttribute(MORE_AFTER, end < items.length - 1);
}

/** The reference for a row's area of whole items, fitted again whenever the page is drawn, the area's width changes or
 * the glass's type has loaded, keeping the item a function picks. */
export function useFittedRow<Area extends HTMLElement>(kept: (items: Element[]) => number) {
  const area = useRef<Area>(null);
  useLayoutEffect(() => {
    const row = area.current;
    if (!row) {
      return undefined;
    }
    const fit = () => {
      fitRow(row, null, kept([...row.children]));
    };
    fit();
    void document.fonts.ready.then(fit);
    const watcher = new ResizeObserver(fit);
    watcher.observe(row);
    return () => {
      watcher.disconnect();
    };
  });
  return area;
}

/** The item of a row that holds the keys' cursor, none where it holds none. */
export function itemWithCursor(items: Element[]): number {
  return items.findIndex((item) => item.querySelector('.cursor'));
}

/** Show what lies past a chevron's end: a row of whole items moved by one item, or an area that scrolls across moved by
 * the width it shows; false where the element is no chevron. */
export function scrollByChevron(element: Element): boolean {
  const chevron = element.closest<HTMLElement>('[data-scroll-run]');
  const area = chevron?.parentElement?.querySelector<HTMLElement>(`:scope > [${RUN_AREA}], :scope > .${SCROLL_AREA}`);
  if (!chevron || !area) {
    return false;
  }
  const step = Number(chevron.dataset.scrollRun);
  if (area.hasAttribute(RUN_AREA)) {
    fitRow(area, Number(area.getAttribute(RUN_AREA)) + step, -1);
  } else {
    area.scrollLeft += step * area.clientWidth;
  }
  return true;
}

/** The class of what holds an area that scrolls across and a chevron at each of its ends. */
export const SCROLLED_ACROSS = 'scrolled-across';

/** Whether an area that scrolls across holds more past its left end, and past its right. */
export function scrolledEnds(area: HTMLElement): { isMoreBefore: boolean; isMoreAfter: boolean } {
  return {
    isMoreBefore: area.scrollLeft > ROUNDING,
    isMoreAfter: area.scrollLeft + area.clientWidth < area.scrollWidth - ROUNDING,
  };
}

/** The reference for what holds an area that scrolls across and its chevrons, marked at each end past which the area
 * holds more, which shows that end's chevron, whenever it is drawn, scrolled or changes size, or the glass's type has
 * loaded. */
export function useScrolledEndsMark() {
  const holder = useRef<HTMLDivElement>(null);
  useLayoutEffect(() => {
    const held = holder.current;
    const area = held?.querySelector<HTMLElement>(`:scope > .${SCROLL_AREA}`);
    if (!held || !area) {
      return undefined;
    }
    const mark = () => {
      const { isMoreBefore, isMoreAfter } = scrolledEnds(area);
      held.toggleAttribute(MORE_BEFORE, isMoreBefore);
      held.toggleAttribute(MORE_AFTER, isMoreAfter);
    };
    mark();
    void document.fonts.ready.then(mark);
    area.addEventListener('scroll', mark);
    const sizes = new ResizeObserver(mark);
    sizes.observe(area);
    return () => {
      area.removeEventListener('scroll', mark);
      sizes.disconnect();
    };
  });
  return holder;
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
 * as the whole lines its holder has room for beside its margins, or as tall as its holder where it holds no more than
 * it shows. */
function endOnWholeLine(holder: HTMLElement, area: HTMLElement): void {
  area.style.maxHeight = '';
  const style = getComputedStyle(area);
  const line = lineOf(area);
  if (line === 0 || area.scrollHeight <= area.clientHeight + 1) {
    return;
  }
  const pads = padding(style.paddingTop) + padding(style.paddingBottom);
  const margins = padding(style.marginTop) + padding(style.marginBottom);
  const lines = Math.floor((holder.clientHeight - pads - margins) / line);
  const isPaddingInside = style.boxSizing === 'border-box';
  area.style.maxHeight = `${(isPaddingInside ? pads : 0) + lines * line}px`;
}

/** The reference for what holds an area that scrolls and its arrows, marked whenever it is drawn, changes size or what it holds does, with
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
    // What the area holds grows with the glass's type, its room unchanged.
    for (const child of area.children) {
      sizes.observe(child);
    }
    return () => {
      sizes.disconnect();
    };
  });
  return holder;
}
