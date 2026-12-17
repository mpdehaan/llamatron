// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
// The room a page's glass has for a drawing, such as the piano roll, in the drawing's own cells: measured whenever the
// glass changes size and told to Rust, which draws as many lines and characters as show, so that a taller window shows
// more of the drawing and a smaller one less (the user, 2026-12-14).
import { useLayoutEffect } from 'preact/hooks';
import type { RefObject } from 'preact';
import type { UiGridCell } from '../generated/descriptions';
import { send } from '../input';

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
  if (!(element instanceof HTMLElement) || !element.classList.contains('character-grid')) {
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
  return { line: Math.floor(y / cell.height), column: Math.floor(x / cell.width) };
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
