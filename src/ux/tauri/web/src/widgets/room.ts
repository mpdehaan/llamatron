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
import type { LineKind, UiGlassRoom, UiGridCell } from '../generated/descriptions';
import { LineKindValues, RoleValues, UiUserInputKinds } from '../generated/descriptions';
import { cellDots, linesClass, OVER_HANDLE_CLASS, roleClass } from './Drawing';
import { fitAndWatch } from './fitting';

/** The room last told to Rust, so that a size unchanged is told once. */
let toldRoom: UiGlassRoom = { note_rows: 0, text_lines: 0, columns: 0, field_columns: 0 };
/** How many characters of a field are measured together, as the width of one is no whole number of pixels. */
const FIELD_CHARACTERS_MEASURED = 100;

/** The size of one character of a drawing, measured by a character drawn inside the drawing, or beside it in its box as a
 * drawing with its kind of lines draws one. */
export function characterSize(box: HTMLElement, lineKind: LineKind = LineKindValues.Text): DOMRect {
  const probe = document.createElement('pre');
  probe.className = `${CHARACTER_GRID} ${linesClass(lineKind)}`;
  Object.assign(probe.style, { position: 'absolute', visibility: 'hidden', flex: 'none', contain: 'none' });
  probe.textContent = '0';
  box.append(probe);
  const cell = probe.getBoundingClientRect();
  probe.remove();
  return cell;
}

/** The width of a character of the values of the fields over a drawing. */
function fieldCharacterWidth(box: HTMLElement): number {
  const probe = document.createElement('div');
  Object.assign(probe.style, {
    position: 'absolute',
    visibility: 'hidden',
    fontFamily: 'var(--font-numbers)',
    fontSize: 'var(--panel-type)',
    width: `${FIELD_CHARACTERS_MEASURED}ch`,
  });
  box.append(probe);
  const { width } = probe.getBoundingClientRect();
  probe.remove();
  return width / FIELD_CHARACTERS_MEASURED;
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
  const shapes = areas[0]?.ownerSVGElement;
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

/** The lines of each kind and the characters of a line of a drawing that show inside a box's padding, under whatever is
 * above the drawing in the box, such as the fields over a pattern's grid; each character as large as the drawing's own,
 * but measured beside it, since one inside it has the whole drawing laid out again. The lines of both kinds are measured
 * whichever the drawing has, as Rust chooses the kind from the room. */
function room(box: HTMLElement, lineKind: LineKind): UiGlassRoom {
  const width = characterSize(box, lineKind).width;
  const noteRow = characterSize(box, LineKindValues.NoteRow).height;
  const textLine = characterSize(box, LineKindValues.Text).height;
  if (width === 0 || noteRow === 0 || textLine === 0) {
    return toldRoom;
  }
  const drawing = box.querySelector(`:scope > .${CHARACTER_GRID}`);
  const style = getComputedStyle(box);
  const across = (start: string, end: string) => Number.parseFloat(start) + Number.parseFloat(end);
  const contentTop = box.getBoundingClientRect().top + Number.parseFloat(style.paddingTop) - box.scrollTop;
  const above = drawing ? drawing.getBoundingClientRect().top - contentTop : 0;
  const height = box.clientHeight - across(style.paddingTop, style.paddingBottom) - above;
  const contentWidth = box.clientWidth - across(style.paddingLeft, style.paddingRight);
  return {
    note_rows: Math.floor(height / noteRow),
    text_lines: Math.floor(height / textLine),
    columns: Math.floor(contentWidth / width),
    field_columns: Math.floor(contentWidth / fieldCharacterWidth(box)),
  };
}

function isSameRoom(one: UiGlassRoom, other: UiGlassRoom): boolean {
  return (
    one.note_rows === other.note_rows &&
    one.text_lines === other.text_lines &&
    one.columns === other.columns &&
    one.field_columns === other.field_columns
  );
}

/** Tells Rust the room the tab box has for a drawing whenever it changes, the drawing's kind of lines and the number of
 * groups of fields over the drawing included; nothing while the page shows no drawing, nor for a dialog's drawing, which
 * takes the room it needs over the page. */
export function useGlassRoom(
  tabBox: RefObject<HTMLElement | null>,
  lineKind: LineKind | null,
  groupsAbove: number,
): void {
  useLayoutEffect(() => {
    const box = tabBox.current;
    if (!box || lineKind === null || box.closest(`.${SUBWINDOW}`)) {
      return undefined;
    }
    const tell = () => {
      const now = room(box, lineKind);
      if (isSameRoom(now, toldRoom)) {
        return;
      }
      toldRoom = now;
      send({ kind: UiUserInputKinds.Room, ...now });
    };
    return fitAndWatch(box, tell);
  }, [tabBox, lineKind, groupsAbove]);
}
