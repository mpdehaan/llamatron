// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
// The layout rules, each a few lines that read the real boxes of the glass the person sees and say what breaks it;
// the test door runs them. Rule 5, that nothing moves from tab to tab or as a value steps, is held by comparing the
// boxes `fieldBoxes` gives before and after.

/** Two edges this close are one edge: the engine places boxes on fractions of a pixel. */
const SAME_EDGE = 0.5;
/** The characters a cell is measured over, so that one character's rounding does not count. */
const CELLS_MEASURED = 100;

/** The glass the person sees: the one on top, never one sliding away. */
export function shownGlass(): HTMLElement | null {
  const glasses = document.querySelectorAll<HTMLElement>('.glass:not(.leaving)');
  return glasses[glasses.length - 1] ?? null;
}

/** The width of one character cell of the glass's pixel type. */
function cellWidth(glass: HTMLElement): number {
  const probe = document.createElement('span');
  probe.textContent = '0'.repeat(CELLS_MEASURED);
  probe.style.position = 'absolute';
  glass.appendChild(probe);
  const width = probe.getBoundingClientRect().width / CELLS_MEASURED;
  probe.remove();
  return width;
}

function isOneEdge(edges: number[]): boolean {
  return edges.every((edge) => Math.abs(edge - edges[0]) < SAME_EDGE);
}

function columns(glass: HTMLElement): HTMLElement[] {
  return [...glass.querySelectorAll<HTMLElement>('.column')];
}

function parts(column: HTMLElement, part: 'label' | 'value'): HTMLElement[] {
  return [...column.querySelectorAll<HTMLElement>(`.field > .${part}`)];
}

/** Rule 1: every value in a column starts at the same left edge; every label the same. */
function rowsAlign(glass: HTMLElement): string[] {
  return columns(glass).flatMap((column, at) =>
    (['label', 'value'] as const)
      .filter((part) => !isOneEdge(parts(column, part).map((element) => element.getBoundingClientRect().left)))
      .map((part) => `1: the ${part}s of column ${at + 1} start at different edges`),
  );
}

/** Rule 2: each column is as wide as its measure in cells says, and what it holds fits inside. */
function columnsMeasure(glass: HTMLElement): string[] {
  const cell = cellWidth(glass);
  return columns(glass).flatMap((column, at) => {
    const style = getComputedStyle(column);
    return (['label', 'value'] as const).flatMap((part) => {
      const cells = Number(style.getPropertyValue(`--${part}-cells`));
      return parts(column, part).flatMap((element) => {
        const width = element.getBoundingClientRect().width;
        const isMeasured = Math.abs(width - cells * cell) < SAME_EDGE;
        const fits = element.scrollWidth <= element.clientWidth + SAME_EDGE;
        return isMeasured && fits ? [] : [`2: "${element.textContent}" in column ${at + 1} is not ${cells} cells wide`];
      });
    });
  });
}

/** Rule 8: exactly one cursor shows in the region that has it. */
function oneCursor(glass: HTMLElement): string[] {
  const count = glass.querySelectorAll('.cursor').length;
  return count === 1 ? [] : [`8: ${count} cursors show`];
}

/** What breaks rules 1, 2 and 8 on the glass the person sees. */
export function brokenRules(): string[] {
  const glass = shownGlass();
  return glass ? [...rowsAlign(glass), ...columnsMeasure(glass), ...oneCursor(glass)] : ['the glass is not shown'];
}

/** The tab box's size and each field's place, by its label, for rule 5. */
export function fieldBoxes(): object {
  const glass = shownGlass();
  const box = glass?.querySelector('.tab-box')?.getBoundingClientRect();
  const fields = [...(glass?.querySelectorAll<HTMLElement>('.field') ?? [])].map((field) => {
    const place = field.getBoundingClientRect();
    return [field.querySelector('.label')?.textContent ?? '', { left: place.left, top: place.top }];
  });
  return { tab_box: box ? { width: box.width, height: box.height } : null, fields: Object.fromEntries(fields) };
}
