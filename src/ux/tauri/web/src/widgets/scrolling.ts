// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
// How an area that scrolls inside its own box is scrolled: how far is the page's own, never Rust's, and scrolling
// never changes a value. The cursor's element is brought into view when the cursor moves, past what stays in place at
// the area's top and left (its scroll padding); dragging a scroll mark's block moves its area with it (3387 A, 3552), a
// chevron a row of tabs by a tab, and a row of columns by a whole column.
import type { RefObject } from 'preact';
import { useLayoutEffect, useRef } from 'preact/hooks';
import { ARRIVING, CHARACTER_GRID, CURSOR, DROPDOWN, GLASS_PAGE, SUBWINDOW } from '../classNames';
import type { UiScroll, UiTargetId } from '../generated/descriptions';
import { UiScrollValues } from '../generated/descriptions';
import { fitAndWatch } from './fitting';
import { SECTION_HEADING_CLASS } from './PlayHead';

/** The classes of a box with scroll arrows and of an area that scrolls inside its own box. */
export const SCROLL_BOX = 'scroll-box';
export const SCROLL_AREA = 'scroll-area';
/** The class of a row of tabs, and the marks on a row of whole items of more items past either end. */
export const TAB_ROW = 'tab-row';
const MORE_BEFORE = 'data-more-before';
const MORE_AFTER = 'data-more-after';

/** A little room for the engine's fractions of a pixel, in pixels. */
const ROUNDING = 1;

/** Whether an area holds more than it shows, up and down, and across. */
export const holdsMoreDown = (area: Element) => area.scrollHeight > area.clientHeight + ROUNDING;
export const holdsMoreAcross = (area: Element) => area.scrollWidth > area.clientWidth + ROUNDING;

function padding(value: string): number {
  return Number.parseFloat(value) || 0;
}

/** The class of a field, a row of its box, of the text under one, and of the heading over one. */
export const FIELD = 'field';
export const FIELD_REMARK = 'field-remark';
export const COLUMN_HEADING = 'column-heading';

/** How far across an element's own things reach: a field's to the end of what the last of them shows, which its row runs
 * on past. */
function endAcross(element: HTMLElement): number {
  const last = element.classList.contains(FIELD) ? element.lastElementChild : null;
  if (!last) {
    return element.getBoundingClientRect().right;
  }
  const contents = document.createRange();
  contents.selectNodeContents(last);
  const shown = contents.getBoundingClientRect();
  return (shown.width > 0 ? shown : last.getBoundingClientRect()).right;
}

/** The box round what some elements show, as a field's label and its value, of one or more. */
export function boxOfShown(elements: HTMLElement[]): DOMRect {
  const boxes = elements.map((element) => element.getBoundingClientRect());
  const [left, top] = [Math.min(...boxes.map((box) => box.left)), Math.min(...boxes.map((box) => box.top))];
  const [right, bottom] = [Math.max(...elements.map(endAcross)), Math.max(...boxes.map((box) => box.bottom))];
  return new DOMRect(left, top, right - left, bottom - top);
}

/** The heading over the field an element is of and the line under it, where the field has them. */
function linesAroundField(element: HTMLElement): HTMLElement[] {
  const field = element.closest(`.${FIELD}`);
  const [above, under] = [field?.previousElementSibling, field?.nextElementSibling];
  const isAround = (line: Element | null | undefined, kind: string): line is HTMLElement =>
    line instanceof HTMLElement && line.classList.contains(kind);
  return [isAround(above, COLUMN_HEADING) ? above : null, isAround(under, FIELD_REMARK) ? under : null].filter(
    (line) => line !== null,
  );
}

/** Scroll an area the least that shows the whole of a thing inside it, the elements it is drawn by, inside its borders,
 * by whole pixels; up and down, a field's heading and the line under it with it. */
function keepInView(area: HTMLElement, elements: HTMLElement[]): void {
  const style = getComputedStyle(area);
  const box = area.getBoundingClientRect();
  const { left: start, right: end } = boxOfShown(elements);
  const lines = boxOfShown([...elements, ...elements.flatMap(linesAroundField)]);
  const top = box.top + padding(style.borderTopWidth) + padding(style.scrollPaddingTop);
  const bottom = box.bottom - padding(style.borderBottomWidth) - padding(style.scrollPaddingBottom);
  const left = box.left + padding(style.scrollPaddingLeft);
  if (lines.top < top) {
    area.scrollTop -= Math.ceil(top - lines.top);
  } else if (lines.bottom > bottom) {
    area.scrollTop += Math.ceil(lines.bottom - bottom);
  }
  if (start < left) {
    area.scrollLeft -= Math.ceil(left - start);
  } else if (end > box.right) {
    // Of a thing wider than the area, its start stays in view.
    area.scrollLeft += Math.min(Math.ceil(end - box.right), Math.floor(start - left));
  }
}

/** What can stand in front, the front first: a dropdown, a dialog, a page over another, and the page under it. */
const FRONTS = [DROPDOWN, SUBWINDOW, ARRIVING, GLASS_PAGE];

/** Scroll what stands in front up or down by as much as it shows under what stays in place at its top, or to the section
 * the cursor is in: its first area that contains more than it shows, where it has one (PgUp and PgDn). */
export function scrollFront(way: UiScroll): void {
  const front = FRONTS.map((kind) => document.querySelector(`.${kind}`)).find((each) => each !== null);
  const areas = [...(front?.querySelectorAll<HTMLElement>(`.${SCROLL_AREA}`) ?? [])];
  const area = areas.find(holdsMoreDown);
  if (!area) {
    return;
  }
  if (way === UiScrollValues.ToSection) {
    scrollToSection(area);
    return;
  }
  const shown = area.clientHeight - padding(getComputedStyle(area).scrollPaddingTop);
  area.scrollTop += way === UiScrollValues.Up ? -shown : shown;
}

/** Scroll an area so that the heading of the section the cursor is in is at its top, the cursor's element then in view;
 * to the area's own top where the cursor is above every heading. */
function scrollToSection(area: HTMLElement): void {
  const cursor = area.querySelector<HTMLElement>(`.${CURSOR}`);
  if (!cursor) {
    return;
  }
  const headings = [...area.querySelectorAll<HTMLElement>(`.${SECTION_HEADING_CLASS}`)];
  const isAfterCursor = (heading: HTMLElement) =>
    (cursor.compareDocumentPosition(heading) & Node.DOCUMENT_POSITION_FOLLOWING) !== 0;
  const heading = headings.filter((each) => !isAfterCursor(each)).at(-1);
  if (!heading) {
    area.scrollTop = 0;
    return;
  }
  const style = getComputedStyle(area);
  const top = area.getBoundingClientRect().top + padding(style.borderTopWidth) + padding(style.scrollPaddingTop);
  area.scrollTop += heading.getBoundingClientRect().top - top;
  keepInView(area, [cursor]);
}

/** The class of a row of columns, whose columns move in blocks. */
export const COLUMN_ROW = 'column-row';
/** The classes of a box of several columns side by side, and of a stack of boxes one under another. */
export const COLUMN_BOX = 'column-box';
export const COLUMN_STACK = 'column-stack';
/** The mark on a row's area that it shows a run of whole items, and the item its run starts at. */
export const RUN_AREA = 'data-first-shown';
/** The mark on a row's area of the room it had when last fitted, a scroll mark's beside it included, in pixels. */
const FITTED_ROOM = 'data-fitted-room';
/** The mark on a row's area too narrow for the one item it shows, which is then set closer: smaller gaps, and the second
 * value of a line of two under its first. */
export const SET_CLOSER = 'data-set-closer';

/** The items of a row's area, in order. */
function itemsIn(area: HTMLElement): HTMLElement[] {
  return [...area.children].filter((item) => item instanceof HTMLElement);
}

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

/** Give a row's area, every item shown, its height as its least: the height of its tallest item, in the size of its
 * type, so that the area changes size with the type, larger or smaller, and is then fitted and measured again. */
function holdTallestHeight(area: HTMLElement): void {
  area.style.minHeight = '';
  const style = getComputedStyle(area);
  const edges = ['paddingTop', 'paddingBottom', 'borderTopWidth', 'borderBottomWidth'] as const;
  const around = edges.reduce((sum, edge) => sum + padding(style[edge]), 0);
  const isPaddingInside = style.boxSizing === 'border-box';
  // The height to the fraction of a pixel, as the area stands, so that holding it moves nothing.
  const height = area.getBoundingClientRect().height - (isPaddingInside ? 0 : around);
  area.style.minHeight = `${height / padding(style.fontSize)}em`;
}

/** The room across that a row's area gives up to the scroll mark beside what it scrolls in, in pixels; none where no
 * mark shows. */
function scrollMarkRoom(area: HTMLElement): number {
  const scrolled = area.closest<HTMLElement>(`.${SCROLL_FRAME} > .${SCROLL_AREA}`);
  const frame = scrolled?.parentElement;
  return scrolled && frame ? frame.clientWidth - scrolled.offsetWidth : 0;
}

/** End a row's area with the room down that it scrolls in, where every item shown ends sooner: a taller item it hides
 * leaves no blank lines to scroll to. */
function endWithScrolledRoom(area: HTMLElement, shown: HTMLElement[]): void {
  const scrolled = area.closest<HTMLElement>(`.${SCROLL_AREA}`);
  if (!scrolled) {
    return;
  }
  const top = area.getBoundingClientRect().top;
  const tallest = Math.max(...shown.map((item) => item.getBoundingClientRect().height));
  const roomDown = scrolled.getBoundingClientRect().top + scrolled.clientHeight - scrolled.scrollTop - top;
  if (tallest <= roomDown && roomDown < area.getBoundingClientRect().height) {
    area.style.minHeight = `${roomDown}px`;
  }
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

/** The property of a row's least width, which only a row wider than its room has. */
const LEAST_WIDTH = 'min-width';

/** Set a row's area closer round the one item it shows, which is wider than the room; one wider all the same is shown
 * whole: the row is as wide as the item, past the room, which scrolls across, so that the chevron at the row's end is
 * past the item. */
function setCloser(area: HTMLElement, item: HTMLElement, room: number): void {
  area.toggleAttribute(SET_CLOSER, true);
  holdTallestHeight(area);
  const reach = reachInRow(item);
  if (reach > room + ROUNDING) {
    area.parentElement?.style.setProperty(LEAST_WIDTH, `${Math.ceil(reach)}px`);
  }
}

/** Measure what is in an area that scrolls, which can be shorter while it is measured, and leave the area scrolled as far
 * as it was, or to its end where it now contains less. */
function measureInPlace(area: HTMLElement | null, measure: () => void): void {
  const scrolled = area?.scrollTop ?? 0;
  measure();
  if (area) {
    area.scrollTop = scrolled;
  }
}

/** Fit a row to its area, what the row is in staying scrolled where it was. */
export function fitRow(area: HTMLElement, first: number | null, kept: number): void {
  measureInPlace(area.closest<HTMLElement>(`.${SCROLL_AREA}`), () => {
    showRun(area, first, kept);
  });
}

/** Show the run of whole items of a row, a row of tabs or of columns, that fits its area, one item at least: from
 * a first item where one is given; else from the first shown before, where the kept item (the cursor's, or the tab
 * chosen) is in that run, or else the run that reaches the kept item from as far left as fits, as the tracker's does;
 * and, where the area has grown wider, from earlier where the items before it now fit too. Every other item is hidden
 * whole, never cut at the area's edge, and each end of the row with items past it is marked, which shows its mark. The
 * area is as tall as its tallest item, shown or hidden, so that fitting it does not change its size, which would fit it
 * again, but ends with the room it scrolls in where only a hidden item reaches past it. */
function showRun(area: HTMLElement, first: number | null, kept: number): void {
  const items = itemsIn(area);
  if (items.length === 0) {
    return;
  }
  area.removeAttribute(SET_CLOSER);
  area.parentElement?.style.removeProperty(LEAST_WIDTH);
  for (const item of items) {
    item.hidden = false;
  }
  holdTallestHeight(area);
  const style = getComputedStyle(area);
  const gap = padding(style.columnGap);
  const room = area.clientWidth - padding(style.paddingLeft) - padding(style.paddingRight);
  const sizes = items.map((item) => ({ width: widthInRow(item), reach: reachInRow(item) }));
  // A run fits where the text of each of its items, standing after the ones before it, reaches no further than the room.
  const fits = (start: number, end: number) => {
    let left = 0;
    let reach = 0;
    for (const size of sizes.slice(start, end + 1)) {
      reach = Math.max(reach, left + size.reach);
      left += size.width + gap;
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
  const unmarkedRoom = room + scrollMarkRoom(area);
  const isWider = unmarkedRoom > Number(area.getAttribute(FITTED_ROOM) ?? unmarkedRoom);
  while (isWider && start > 0 && fits(start - 1, end)) {
    start -= 1;
  }
  area.setAttribute(FITTED_ROOM, String(unmarkedRoom));
  items.forEach((item, at) => (item.hidden = at < start || at > end));
  const shown = items[start];
  if (shown && !fits(start, end)) {
    setCloser(area, shown, room);
  }
  endWithScrolledRoom(area, items.slice(start, end + 1));
  markShownHeight(area, items.slice(start, end + 1));
  area.setAttribute(RUN_AREA, String(start));
  area.parentElement?.toggleAttribute(MORE_BEFORE, start > 0);
  area.parentElement?.toggleAttribute(MORE_AFTER, end < items.length - 1);
}

/** The reference for a row's area of whole items, keeping the item a function picks: fitted again where the row is
 * drawn from another description than it was last fitted to, where the item kept is another or hidden, where the
 * area's width changes, and once the glass's type has loaded; a page drawn again with the row as it was, such as a
 * move of the cursor that stays on the item kept, leaves it as fitted. */
export function useFittedRow<Area extends HTMLElement>(kept: (items: Element[]) => number, shown: object) {
  const area = useRef<Area>(null);
  const now = useRef({ shown, kept });
  now.current = { shown, kept };
  const fitted = useRef<{ shown: object; kept: number } | null>(null);
  // The first of the two effects, so that a row just drawn is fitted once and the second finds it as fitted.
  useLayoutEffect(() => {
    const row = area.current;
    if (!row) {
      return undefined;
    }
    return fitAndWatch(row, () => {
      const item = now.current.kept(itemsIn(row));
      fitted.current = { shown: now.current.shown, kept: item };
      fitRow(row, null, item);
    });
  }, []);
  useLayoutEffect(() => {
    const row = area.current;
    if (!row) {
      return;
    }
    const items = itemsIn(row);
    const item = kept(items);
    const isAsFitted = fitted.current?.shown === shown && fitted.current.kept === item;
    if (isAsFitted && !items[item]?.hidden) {
      return;
    }
    fitted.current = { shown, kept: item };
    fitRow(row, null, item);
  });
  return area;
}

/** The item of a row that holds the keys' cursor, none where it holds none. */
export function itemWithCursor(items: Element[]): number {
  return items.findIndex((item) => item.querySelector(`.${CURSOR}`));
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

/** The class of what holds an area that scrolls and its scroll marks, and its marks where the area holds more than it
 * shows up and down, and across, which show the marks. */
export const SCROLL_FRAME = 'scroll-frame';
export const OVERFLOWS = 'data-overflows';
export const OVERFLOWS_ACROSS = 'data-overflows-across';
/** The class of what contains a page with a line above its tabs, which scrolls as a whole where the glass is too short
 * for its tiles and a few of its settings, and that page's scroll mark. */
export const WHOLE_PAGE = 'whole-page';
/** The class of what holds a details page's tab box and its scroll mark. */
export const TAB_FRAME = 'tab-frame';

/** The class of the thin track beside an area that scrolls, of the one under an area that scrolls across, and of the
 * block on it showing where the area stands. */
export const SCROLL_MARK = 'scroll-mark';
export const ACROSS_MARK = 'across-mark';
export const SCROLL_BLOCK = 'scroll-block';

/** Start dragging a scroll mark's block, which scrolls the area beside it as far, in the share of what the area holds,
 * as the block moves along its track, until the press is let go (3552); false where the press is on no block. */
export function dragScrollBlock(event: PointerEvent): boolean {
  const block = event.target instanceof Element ? event.target.closest<HTMLElement>(`.${SCROLL_BLOCK}`) : null;
  const track = block?.parentElement;
  const area = track?.parentElement?.querySelector<HTMLElement>(`:scope > .${SCROLL_AREA}`);
  if (!block || !track || !area) {
    return false;
  }
  const isAcross = track.classList.contains(ACROSS_MARK);
  const from = isAcross ? event.clientX : event.clientY;
  const scrolled = isAcross ? area.scrollLeft : area.scrollTop;
  const move = (moved: PointerEvent) => {
    const along = (isAcross ? moved.clientX : moved.clientY) - from;
    const [held, room] = isAcross ? [area.scrollWidth, track.clientWidth] : [area.scrollHeight, track.clientHeight];
    const to = scrolled + (along * held) / Math.max(room, 1);
    if (isAcross) {
      area.scrollLeft = to;
    } else {
      area.scrollTop = to;
    }
  };
  followPointerUntilLetGo(move);
  return true;
}

/** Follow the pointer wherever it goes in the window, off what was pressed as on it, until it is let go. */
export function followPointerUntilLetGo(move: (moved: PointerEvent) => void): void {
  const end = () => {
    window.removeEventListener('pointermove', move);
    window.removeEventListener('pointerup', end);
    window.removeEventListener('pointercancel', end);
  };
  window.addEventListener('pointermove', move);
  window.addEventListener('pointerup', end);
  window.addEventListener('pointercancel', end);
}

/** The height of a line of an area's text: its drawing's, where it holds one, whose lines its rows are. */
export function lineOf(area: HTMLElement): number {
  const text = area.querySelector<HTMLElement>(`.${CHARACTER_GRID}`) ?? area;
  return padding(getComputedStyle(text).lineHeight);
}

/** An area that holds more than it shows ended on a whole line of its text, so that no row shows cut in half: as tall
 * as the whole lines its holder has room for beside its margins, or as tall as its holder where it holds no more than
 * it shows. */
function endOnWholeLine(holder: HTMLElement, area: HTMLElement): void {
  measureInPlace(area, () => {
    area.style.maxHeight = '';
    measureWholeLines(holder, area);
  });
}

/** The height of a holder's mark under its area, with its margins, which the area's room leaves to it; none where the
 * holder has no such mark or it is not shown. */
function acrossMarkHeight(holder: HTMLElement): number {
  const mark = holder.querySelector<HTMLElement>(`:scope > .${ACROSS_MARK}`);
  if (!mark || mark.getClientRects().length === 0) {
    return 0;
  }
  const style = getComputedStyle(mark);
  return mark.getBoundingClientRect().height + padding(style.marginTop) + padding(style.marginBottom);
}

/** The area's height set to the whole lines its holder has room for, where it contains more than it shows. */
function measureWholeLines(holder: HTMLElement, area: HTMLElement): void {
  const style = getComputedStyle(area);
  const line = lineOf(area);
  if (line === 0 || !holdsMoreDown(area)) {
    return;
  }
  const pads = padding(style.paddingTop) + padding(style.paddingBottom);
  const margins = padding(style.marginTop) + padding(style.marginBottom);
  const lines = Math.floor((holder.clientHeight - acrossMarkHeight(holder) - pads - margins) / line);
  const isPaddingInside = style.boxSizing === 'border-box';
  area.style.maxHeight = `${(isPaddingInside ? pads : 0) + lines * line}px`;
}

/** The properties on a scroll mark of how far along its holder its track starts, level with its area, of its track's
 * length, and of its block's start and length, as lengths or as shares of the track. */
export const TRACK_START = '--track-start';
export const TRACK_LENGTH = '--track-length';
export const BLOCK_START = '--block-start';
export const BLOCK_LENGTH = '--block-length';

/** One way an area scrolls, up and down or across: how far it has scrolled, how far it shows, how far it holds, and
 * where it starts in its holder. */
interface UiScrollWay {
  scrolled: number;
  shown: number;
  held: number;
  start: number;
}

/** How far an area's top and left stand inside its holder's room for what it holds, inside its border and padding. */
function startInHolder(holder: HTMLElement, area: HTMLElement): { top: number; left: number } {
  const style = getComputedStyle(holder);
  const [outer, inner] = [holder.getBoundingClientRect(), area.getBoundingClientRect()];
  return {
    top: inner.top - outer.top - holder.clientTop - padding(style.paddingTop),
    left: inner.left - outer.left - holder.clientLeft - padding(style.paddingLeft),
  };
}

function downOf(holder: HTMLElement, area: HTMLElement): UiScrollWay {
  const start = startInHolder(holder, area).top;
  return { scrolled: area.scrollTop, shown: area.clientHeight, held: area.scrollHeight, start };
}

function acrossOf(holder: HTMLElement, area: HTMLElement): UiScrollWay {
  const start = startInHolder(holder, area).left;
  return { scrolled: area.scrollLeft, shown: area.clientWidth, held: area.scrollWidth, start };
}

/** Place a scroll mark, where the holder has one: its track level with the area and as long as what it shows, and its
 * block as long, out of the track's length, as the share of the area it shows, and as far along as the share scrolled
 * past, in whole pixels. */
function placeScrollBlock(track: HTMLElement | null, way: UiScrollWay): void {
  if (!track || way.held === 0) {
    return;
  }
  const room = way.shown;
  track.style.setProperty(TRACK_START, `${Math.round(way.start)}px`);
  track.style.setProperty(TRACK_LENGTH, `${room}px`);
  track.style.setProperty(BLOCK_START, `${Math.round((way.scrolled / way.held) * room)}px`);
  track.style.setProperty(BLOCK_LENGTH, `${Math.round((way.shown / way.held) * room)}px`);
}

/** Place a holder's scroll marks beside and under its area. */
function placeScrollBlocks(holder: HTMLElement, area: HTMLElement): void {
  placeScrollBlock(holder.querySelector(`:scope > .${SCROLL_MARK}:not(.${ACROSS_MARK})`), downOf(holder, area));
  placeScrollBlock(holder.querySelector(`:scope > .${ACROSS_MARK}`), acrossOf(holder, area));
}

/** Where an area that holds more than it shows stops: on a whole line of its text, so that no row shows cut in half,
 * or anywhere, where its rows are no lines of text, as Arrange's. */
export const AREA_END = { WholeLine: 'WholeLine', Anywhere: 'Anywhere' } as const;
type UiAreaEnd = (typeof AREA_END)[keyof typeof AREA_END];
/** The mark on a holder whose area stops anywhere. */
export const ENDS_ANYWHERE = 'data-ends-anywhere';

/** What an area that scrolls inside its frame shows: the thing the cursor is on, the search typed that changes the rows
 * round it, where the area stops, and what places the frame, where its room follows from its place. */
export interface UiScrolling {
  cursor: UiTargetId | null;
  search?: string | undefined;
  end?: UiAreaEnd;
  place?: (frame: HTMLElement) => void;
}

/** The reference for the frame of an area that scrolls. Whenever it is drawn it is placed; then, and whenever it or what
 * it holds changes size, its area ends where its kind ends and the frame is marked with whether the area holds more
 * than it shows, up and down and across; and last, where the cursor moved or a search typed changed the rows round it,
 * the cursor's element is brought into view, in the area as it then ends, so that its row shows whole. The scroll
 * marks' blocks are placed each time, and whenever the area scrolls. */
export function useScrollFrame(shown: RefObject<HTMLDivElement | null>, scrolling: UiScrolling) {
  const { cursor, search, end = AREA_END.WholeLine, place } = scrolling;
  const holder = useRef<HTMLDivElement>(null);
  useLayoutEffect(() => {
    const held = holder.current;
    const area = shown.current;
    const room = held?.parentElement;
    if (!held || !area || !room) {
      return;
    }
    place?.(held);
    held.toggleAttribute(ENDS_ANYWHERE, end === AREA_END.Anywhere);
    const mark = () => {
      if (end === AREA_END.WholeLine) {
        endOnWholeLine(held, area);
      }
      held.toggleAttribute(OVERFLOWS, holdsMoreDown(area));
      held.toggleAttribute(OVERFLOWS_ACROSS, holdsMoreAcross(area));
      placeScrollBlocks(held, area);
    };
    mark();
    // The mark beside an area that holds more than it shows takes room of its own.
    place?.(held);
    const sizes = new ResizeObserver(mark);
    sizes.observe(room);
    // What the area holds grows with the glass's type, its room unchanged.
    for (const child of area.children) {
      sizes.observe(child);
    }
    const scrolled = () => {
      placeScrollBlocks(held, area);
    };
    area.addEventListener('scroll', scrolled);
    return () => {
      sizes.disconnect();
      area.removeEventListener('scroll', scrolled);
    };
  });
  useLayoutEffect(() => {
    const elements = [...(shown.current?.querySelectorAll<HTMLElement>(`[data-target="${cursor}"]`) ?? [])];
    if (shown.current && elements.length > 0) {
      keepInView(shown.current, elements);
    }
  }, [cursor, search]);
  return holder;
}
