// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
// The room a page's glass has for a drawing, such as the piano roll, in the drawing's own cells: measured whenever the
// glass changes size and told to Rust, which draws as many lines and characters as show, so that a taller window shows
// more of the drawing and a smaller one less (the user, 2026-12-14).
import { useLayoutEffect } from 'preact/hooks';
import type { RefObject } from 'preact';
import type { UiGridCell } from '../generated/descriptions';
import { RoleValues } from '../generated/descriptions';
import { send } from '../input';
import { cellDots, OVER_HANDLE_CLASS, roleClass } from './Drawing';

/** The room last told, so that a size unchanged is told once. */
let told = { lines: 0, columns: 0 };

/** The size of one character of a drawing, measured by a character drawn inside a box as the drawing draws one. */
export function characterSize(box: HTMLElement): DOMRect {
  const probe = document.createElement('pre');
  probe.className = 'character-grid';
  Object.assign(probe.style, { position: 'absolute', visibility: 'hidden', flex: 'none' });
  probe.textContent = '0';
  box.append(probe);
  const cell = probe.getBoundingClientRect();
  probe.remove();
  return cell;
}

/** The character of a drawing under the pointer, by its line and column from the drawing's top left; none off a
 * drawing, so that Rust puts the drawing's cursor on the cell clicked. */
export function gridCell(element: Element, event: PointerEvent): UiGridCell | null {
  const at = pointerDot(element, event);
  if (!at) {
    return null;
  }
  const dots = cellDots();
  const column = Math.floor(at.x / dots.across);
  return { line: Math.floor(at.y / dots.down), column, dot: Math.floor(at.x) - column * dots.across };
}

/** Where the pointer stands in a drawing, in dots across and down from its top left; none off a drawing. */
function pointerDot(element: Element, event: PointerEvent): { x: number; y: number } | null {
  if (!(element instanceof HTMLElement) || !element.classList.contains(CHARACTER_GRID)) {
    return null;
  }
  const cell = characterSize(element);
  if (cell.width === 0 || cell.height === 0) {
    return null;
  }
  const box = element.getBoundingClientRect();
  const style = getComputedStyle(element);
  const x = event.clientX - box.left - Number.parseFloat(style.paddingLeft) + element.scrollLeft;
  const y = event.clientY - box.top - Number.parseFloat(style.paddingTop) + element.scrollTop;
  if (x < 0 || y < 0) {
    return null;
  }
  const dots = cellDots();
  return { x: (x / cell.width) * dots.across, y: (y / cell.height) * dots.down };
}

/** The class of a drawing, and the mark of a drag handle's bar shown while the pointer is over its area. */
const CHARACTER_GRID = 'character-grid';
const HANDLE_SHOWN_ATTRIBUTE = 'data-handle-shown';

/** The drag handle of a drawing whose area holds a dot. */
function handleAt(grid: HTMLElement, at: { x: number; y: number }): SVGRectElement | undefined {
  const bars = grid.querySelectorAll<SVGRectElement>(`.${roleClass(RoleValues.DragHandle)}`);
  return Array.from(bars).find((bar) => {
    const [left, top] = [Number(bar.dataset.areaLeft), Number(bar.dataset.areaTop)];
    const [width, height] = [Number(bar.dataset.areaWidth), Number(bar.dataset.areaHeight)];
    return at.x >= left && at.x < left + width && at.y >= top && at.y < top + height;
  });
}

/** The pointer moved: the bar of the drag handle whose area it is over shown and the drawing's pointer the
 * left-and-right resize arrow, every other bar hidden (the user, 2026-12-17). */
export function showHandleUnder(event: PointerEvent): void {
  for (const bar of document.querySelectorAll(`[${HANDLE_SHOWN_ATTRIBUTE}]`)) {
    bar.removeAttribute(HANDLE_SHOWN_ATTRIBUTE);
  }
  for (const grid of document.querySelectorAll(`.${OVER_HANDLE_CLASS}`)) {
    grid.classList.remove(OVER_HANDLE_CLASS);
  }
  const grid = event.target instanceof Element ? event.target.closest<HTMLElement>(`.${CHARACTER_GRID}`) : null;
  const at = grid ? pointerDot(grid, event) : null;
  const bar = grid && at ? handleAt(grid, at) : undefined;
  if (grid && bar) {
    bar.setAttribute(HANDLE_SHOWN_ATTRIBUTE, '');
    grid.classList.add(OVER_HANDLE_CLASS);
  }
}

/** The lines and characters of a line of a drawing that show inside a box's padding, under whatever stands above the
 * drawing in the box, such as the fields over a pattern's piano roll. */
function room(box: HTMLElement): { lines: number; columns: number } {
  const cell = characterSize(box);
  if (cell.width === 0 || cell.height === 0) {
    return told;
  }
  const style = getComputedStyle(box);
  const across = (start: string, end: string) => Number.parseFloat(start) + Number.parseFloat(end);
  const drawing = box.querySelector(':scope > .character-grid');
  const contentTop = box.getBoundingClientRect().top + Number.parseFloat(style.paddingTop) - box.scrollTop;
  const above = drawing ? drawing.getBoundingClientRect().top - contentTop : 0;
  const height = box.clientHeight - across(style.paddingTop, style.paddingBottom) - above;
  const width = box.clientWidth - across(style.paddingLeft, style.paddingRight);
  return { lines: Math.floor(height / cell.height), columns: Math.floor(width / cell.width) };
}

/** Tells Rust the room the tab box holds for a drawing whenever it changes; nothing while the page shows no drawing, nor
 * for a dialog's drawing, which takes the room it needs over the page. */
export function useGlassRoom(tabBox: RefObject<HTMLElement | null>, hasDrawing: boolean): void {
  useLayoutEffect(() => {
    const box = tabBox.current;
    if (!box || !hasDrawing || box.closest('.subwindow')) {
      return;
    }
    const tell = () => {
      const now = room(box);
      if (now.lines === told.lines && now.columns === told.columns) {
        return;
      }
      told = now;
      send({ kind: 'Room', ...now });
    };
    tell();
    const sizes = new ResizeObserver(tell);
    sizes.observe(box);
    // A character's size changes, the box's not, when the glass's type arrives after the first measure.
    document.fonts.addEventListener('loadingdone', tell);
    void document.fonts.ready.then(tell);
    return () => {
      sizes.disconnect();
      document.fonts.removeEventListener('loadingdone', tell);
    };
  }, [tabBox, hasDrawing]);
}
