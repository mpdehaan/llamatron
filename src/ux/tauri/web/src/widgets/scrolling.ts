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

/** Give a row's area, every item shown, its height as its least: the height of its tallest item. */
function holdTallestHeight(area: HTMLElement): void {
  area.style.minHeight = '';
  const style = getComputedStyle(area);
  const edges = ['paddingTop', 'paddingBottom', 'borderTopWidth', 'borderBottomWidth'] as const;
  const around = edges.reduce((sum, edge) => sum + padding(style[edge]), 0);
  const isPaddingInside = style.boxSizing === 'border-box';
  // The height to the fraction of a pixel, as the area stands, so that holding it moves nothing.
  area.style.minHeight = `${area.getBoundingClientRect().height - (isPaddingInside ? 0 : around)}px`;
}

/** The property on a row's holder of how far down from its top the row's shown items reach. */
const SHOWN_HEIGHT = '--shown-height';

/** Mark on a row's holder how far down from its top its shown items reach, in pixels, so that its chevrons stand level
 * with them rather than with the row's height, which a taller hidden item holds. */
function markShownHeight(area: HTMLElement, shown: HTMLElement[]): void {
  const holder = area.parentElement;
  if (!holder) {
    return;
  }
  const bottom = Math.max(...shown.map((item) => item.getBoundingClientRect().bottom));
  holder.style.setProperty(SHOWN_HEIGHT, `${bottom - holder.getBoundingClientRect().top}px`);
}

/** Show the run of whole items of a row, a row of tabs or of columns, that fits its area: from
 * a first item where one is given; else from the first shown before, where the kept item (the cursor's, or the tab
 * chosen) is in that run, or else the run that reaches the kept item from as far left as fits, as the tracker's does;
 * and, where the area has grown wider, from earlier where the items before it now fit too. Every other item is hidden
 * whole, never cut at the area's edge, and each end of the row with items past it is marked, which shows its mark. The
 * area keeps the height of its tallest item, shown or hidden, so that fitting it never changes its size, which would
 * fit it again. */
export function fitRow(area: HTMLElement, first: number | null, kept: number): void {
  const items = [...area.children] as HTMLElement[];
  if (items.length === 0) {
    return;
  }
  for (const item of items) {
    item.hidden = false;
  }
  holdTallestHeight(area);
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
  markShownHeight(area, items.slice(start, end + 1));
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

/** Move a row of whole items by one item at its chevron's end; false where the element is no chevron. */
export function scrollByChevron(element: Element): boolean {
  const chevron = element.closest<HTMLElement>('[data-scroll-run]');
  const area = chevron?.parentElement?.querySelector<HTMLElement>(`:scope > [${RUN_AREA}]`);
  if (!chevron || !area) {
    return false;
  }
  fitRow(area, Number(area.getAttribute(RUN_AREA)) + Number(chevron.dataset.scrollRun), -1);
  return true;
}

/** The class of what holds an area that scrolls and the text arrows beside it, and its mark where the area holds more
 * than it shows, which shows the arrows. */
export const SCROLLED_BY_ARROWS = 'scrolled-by-arrows';
export const OVERFLOWS = 'data-overflows';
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
  // Measured unbounded, the area would let go of how far it is scrolled past what it then shows; it scrolls back.
  const scrolled = area.scrollTop;
  area.style.maxHeight = '';
  measureWholeLines(holder, area);
  area.scrollTop = scrolled;
}

/** The area's height set to the whole lines its holder has room for, where it holds more than it shows. */
function measureWholeLines(holder: HTMLElement, area: HTMLElement): void {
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

/** The class of the thin track beside an area that scrolls, and of the block on it showing where the area stands. */
export const SCROLL_MARK = 'scroll-mark';
export const SCROLL_BLOCK = 'scroll-block';
/** The properties on a scroll mark of its track's height and of its block's top and height, in pixels. */
const TRACK_HEIGHT = '--track-height';
const BLOCK_TOP = '--block-top';
const BLOCK_HEIGHT = '--block-height';

/** Place the scroll mark beside an area, where the holder has one: its track as tall as the area, which ends on a
 * whole line short of its holder, and its block as tall, out of the track's height, as the share of the area's rows
 * it shows, and as far down as the share of its rows scrolled past, in whole pixels. */
function placeScrollBlock(holder: HTMLElement, area: HTMLElement): void {
  const track = holder.querySelector<HTMLElement>(`:scope > .${SCROLL_MARK}`);
  if (!track || area.scrollHeight === 0) {
    return;
  }
  const room = area.clientHeight;
  track.style.setProperty(TRACK_HEIGHT, `${room}px`);
  track.style.setProperty(BLOCK_TOP, `${Math.round((area.scrollTop / area.scrollHeight) * room)}px`);
  track.style.setProperty(BLOCK_HEIGHT, `${Math.round((area.clientHeight / area.scrollHeight) * room)}px`);
}

/** The reference for what holds an area that scrolls and its arrows or scroll mark, marked whenever it is drawn, changes
 * size or what it holds does, with whether the area holds more than it shows, the area ending on a whole line, and its
 * scroll mark's block placed then and whenever the area scrolls. */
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
      if (held && area) {
        placeScrollBlock(held, area);
      }
    };
    mark();
    const room = held?.parentElement;
    if (!held || !area || !room) {
      return;
    }
    const sizes = new ResizeObserver(mark);
    sizes.observe(room);
    // What the area holds grows with the glass's type, its room unchanged.
    for (const child of area.children) {
      sizes.observe(child);
    }
    const scrolled = () => {
      placeScrollBlock(held, area);
    };
    area.addEventListener('scroll', scrolled);
    return () => {
      sizes.disconnect();
      area.removeEventListener('scroll', scrolled);
    };
  });
  return holder;
}
