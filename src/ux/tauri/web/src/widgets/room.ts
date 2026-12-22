// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
// The room a page's glass has for a drawing, such as the piano roll, in the drawing's own cells: measured whenever the
// glass changes size and told to Rust, which draws as many lines and characters as show, so that a taller window shows
// more of the drawing and a smaller one less (the user, 2026-12-14).
import { useLayoutEffect } from 'preact/hooks';
import type { RefObject } from 'preact';
import { send } from '../bridge';
import { CHARACTER_GRID, SUBWINDOW } from '../classNames';
import type { LineKind, UiGridCell } from '../generated/descriptions';
import { RoleValues, UiUserInputKinds } from '../generated/descriptions';
import { cellDots, OVER_HANDLE_CLASS, roleClass } from './Drawing';

/** The room last told to Rust, so that a size unchanged is told once. */
let toldRoom = { lines: 0, columns: 0 };

/** The size of one character of a drawing, measured by a character drawn inside a box as the drawing draws one. */
export function characterSize(box: HTMLElement): DOMRect {
  const probe = document.createElement('pre');
  probe.className = CHARACTER_GRID;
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

/** Whether the pointer stands in one of a drawing's drag handles' areas, read in the dots of the shapes laid under the
 * drawing's text, which stretch over it, so that no character is measured as the pointer moves. */
function isOnHandle(grid: HTMLElement, event: PointerEvent): boolean {
  const areas = grid.querySelectorAll<SVGRectElement>(`.${roleClass(RoleValues.DragHandle)}`);
  const shapes = areas.length > 0 ? areas[0].ownerSVGElement : null;
  if (!shapes) {
    return false;
  }
  const [box, dots] = [shapes.getBoundingClientRect(), shapes.viewBox.baseVal];
  if (box.width === 0 || box.height === 0) {
    return false;
  }
  const x = ((event.clientX - box.left) / box.width) * dots.width;
  const y = ((event.clientY - box.top) / box.height) * dots.height;
  return Array.from(areas).some((area) => {
    const [left, top] = [area.x.baseVal.value, area.y.baseVal.value];
    const [width, height] = [area.width.baseVal.value, area.height.baseVal.value];
    return x >= left && x < left + width && y >= top && y < top + height;
  });
}

/** The pointer moved: the drawing's pointer the left-and-right resize arrow while it is over a drag handle's area,
 * which is drawn as nothing (the user, 2026-12-17). */
export function markPointerOverHandle(event: PointerEvent): void {
  for (const grid of document.querySelectorAll(`.${OVER_HANDLE_CLASS}`)) {
    grid.classList.remove(OVER_HANDLE_CLASS);
  }
  const grid = event.target instanceof Element ? event.target.closest<HTMLElement>(`.${CHARACTER_GRID}`) : null;
  if (grid && isOnHandle(grid, event)) {
    grid.classList.add(OVER_HANDLE_CLASS);
  }
}

/** The lines and characters of a line of a drawing that show inside a box's padding, under whatever stands above the
 * drawing in the box, such as the fields over a pattern's piano roll; each line as tall as the drawing's own. */
function room(box: HTMLElement): { lines: number; columns: number } {
  const cell = characterSize(box);
  if (cell.width === 0 || cell.height === 0) {
    return toldRoom;
  }
  const style = getComputedStyle(box);
  const across = (start: string, end: string) => Number.parseFloat(start) + Number.parseFloat(end);
  const drawing = box.querySelector(`:scope > .${CHARACTER_GRID}`);
  const line = drawing ? Number.parseFloat(getComputedStyle(drawing).lineHeight) : cell.height;
  const contentTop = box.getBoundingClientRect().top + Number.parseFloat(style.paddingTop) - box.scrollTop;
  const above = drawing ? drawing.getBoundingClientRect().top - contentTop : 0;
  const height = box.clientHeight - across(style.paddingTop, style.paddingBottom) - above;
  const width = box.clientWidth - across(style.paddingLeft, style.paddingRight);
  return { lines: Math.floor(height / line), columns: Math.floor(width / cell.width) };
}

/** Tells Rust the room the tab box holds for a drawing whenever it changes, the drawing's kind of lines included; nothing
 * while the page shows no drawing, nor for a dialog's drawing, which takes the room it needs over the page. */
export function useGlassRoom(tabBox: RefObject<HTMLElement | null>, lineKind: LineKind | null): void {
  useLayoutEffect(() => {
    const box = tabBox.current;
    if (!box || lineKind === null || box.closest(`.${SUBWINDOW}`)) {
      return;
    }
    const tell = () => {
      const now = room(box);
      if (now.lines === toldRoom.lines && now.columns === toldRoom.columns) {
        return;
      }
      toldRoom = now;
      send({ kind: UiUserInputKinds.Room, ...now });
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
  }, [tabBox, lineKind]);
}
