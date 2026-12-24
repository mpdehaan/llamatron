// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
// A character that is not one cell wide in a type of the glass, such as the organ's ⅓, which the glass's type lacks,
// or Arrange's × in the numbers' type, drawn in a box one cell wide, so that every character takes one cell as Rust
// counts it (2711 A, 3003 A). Every text the page draws passes through here once, as the toolkit makes each element and
// fragment: such a character is put in a box, which, once placed, measures the character in the type of the place it
// stands in (a drawing's own, say) and fits it to one cell there, shrunk where it is wider and centered where narrower.
import { type ComponentChild, type ComponentChildren, Fragment, type VNode, options } from 'preact';
import { characters } from './characters';

/** The properties naming the glass's types (tokens.css): its own, and the numbers' that its grids are drawn in. */
const GLASS_FONT = '--font-glass';
const GLASS_FONTS = [GLASS_FONT, '--font-numbers'];
/** The property naming the label type, whose characters are each as wide as they are. */
const LABEL_FONT = '--font-labels';
/** The size a type is measured at: large, so that a width is measured finely. */
const MEASURED_SIZE = '100px';
/** A character every type draws one cell wide, and the class and property of a character's box (widgets.css). */
const CELL_CHARACTER = '0';
const ONE_CELL = 'one-cell';
const CELL_SHARE = '--cell-share';
/** How far a width may differ from a cell's and still be one cell, in pixels at the measured size. */
const SAME_WIDTH = 0.5;
/** A text of the printable characters of the first 128 and line breaks alone, which every type of the glass draws one
 * cell wide. */
const PLAIN = /^[\n -~]*$/u;

/** Each character measured in a type, by the type and the character: the share of its size that fits one cell, none
 * where it is one cell wide there. A type that has not loaded, or whose faces the page has not yet listed, is measured
 * in the type the system falls back to, so every share is forgotten and measured again whenever a type loads. */
const shares = new Map<string, number | null>();
/** Whether each character is one cell wide in every type of the glass, forgotten with the shares: the style sheet is
 * asked for the types once a character, not at each text drawn. */
const oneCellEverywhere = new Map<string, boolean>();
const measurer = document.createElement('canvas').getContext('2d');
/** Whether a character was measured since a type last loaded, perhaps before its own type had. */
let isMeasuredSinceLoad = false;

/** A type of the glass, by the property naming it, at the measured size. */
function fontOf(property: string): string {
  return `${MEASURED_SIZE} ${getComputedStyle(document.documentElement).getPropertyValue(property)}`;
}

/** A character's share of its size that fits one cell of a type, at most the whole: none where it is one cell wide
 * there. */
function cellShare(character: string, font: string): number | null {
  const key = `${font}${character}`;
  const known = shares.get(key);
  if (known !== undefined) {
    return known;
  }
  if (!measurer) {
    return null;
  }
  isMeasuredSinceLoad = true;
  measurer.font = font;
  const cell = measurer.measureText(CELL_CHARACTER).width;
  const width = measurer.measureText(character).width;
  const share = Math.abs(width - cell) < SAME_WIDTH ? null : Math.min(1, cell / width);
  shares.set(key, share);
  return share;
}

/** Whether a character is one cell wide in every type of the glass, so that it needs no box wherever it stands. */
function isOneCellEverywhere(character: string): boolean {
  const isOneCell =
    oneCellEverywhere.get(character) ??
    GLASS_FONTS.every((property) => cellShare(character, fontOf(property)) === null);
  oneCellEverywhere.set(character, isOneCell);
  return isOneCell;
}

/** The first type a list of them names. */
function firstType(types: string): string {
  return (types.split(',')[0] ?? '').replace(/['"]/gu, '').trim();
}

/** A box placed: its character fitted to one cell of the type it is in, or left as it is in the label type, which
 * has no cells. */
function fitBox(box: HTMLElement | null): void {
  const place = box?.parentElement;
  if (!box || !place) {
    return;
  }
  const style = getComputedStyle(place);
  const labels = getComputedStyle(document.documentElement).getPropertyValue(LABEL_FONT);
  if (firstType(style.fontFamily) === firstType(labels)) {
    return;
  }
  const share = cellShare(box.textContent, `${style.fontWeight} ${MEASURED_SIZE} ${style.fontFamily}`);
  if (share !== null) {
    box.style.setProperty(CELL_SHARE, String(share));
  }
}

/** A text with each character not one cell wide in a type of the glass put in its box. */
function fitText(text: string): ComponentChild {
  if (PLAIN.test(text)) {
    return text;
  }
  const parts: ComponentChild[] = [];
  let run = '';
  for (const character of characters(text)) {
    if (isOneCellEverywhere(character)) {
      run += character;
      continue;
    }
    parts.push(run);
    run = '';
    parts.push(
      <span class={ONE_CELL} ref={fitBox}>
        {character}
      </span>,
    );
  }
  parts.push(run);
  return parts.length === 1 ? text : parts;
}

function fitChildren(children: ComponentChildren): ComponentChildren {
  if (typeof children === 'string') {
    return fitText(children);
  }
  return Array.isArray(children) ? children.map((child: ComponentChildren) => fitChildren(child)) : children;
}

/** Puts each character not one cell wide in a type of the glass in its box, in every text an element or a fragment
 * holds. */
export function fitCharactersToOneCell(): void {
  const before = options.vnode?.bind(options);
  options.vnode = (vnode: VNode<{ children?: ComponentChildren; class?: string }>) => {
    if (typeof vnode.type === 'string' || vnode.type === Fragment) {
      const { props } = vnode;
      if (props.children !== undefined && props.class !== ONE_CELL) {
        props.children = fitChildren(props.children);
      }
    }
    before?.(vnode);
  };
}

/** Every character measured anew in a window drawn again. */
function measureAgain(drawAgain: () => void): void {
  isMeasuredSinceLoad = false;
  shares.clear();
  oneCellEverywhere.clear();
  drawAgain();
}

/** Loads the glass's types, and draws the window again, every character measured anew, whenever a type loads after a
 * character was measured, and once both types have loaded, so that every drawing measures each character in its own
 * type however soon it is drawn and in whatever order the loads end. */
export function loadGlassFont(drawAgain: () => void): void {
  document.fonts.addEventListener('loadingdone', () => {
    if (isMeasuredSinceLoad) {
      measureAgain(drawAgain);
    }
  });
  const loaded = () => {
    measureAgain(drawAgain);
  };
  void Promise.all(GLASS_FONTS.map((property) => document.fonts.load(fontOf(property)))).then(loaded, loaded);
}
