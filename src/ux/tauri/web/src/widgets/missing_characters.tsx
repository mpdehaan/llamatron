// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
// A character the glass's type lacks, such as the organ's ⅓, drawn in a box one cell wide, its glyph from the type the
// system falls back to made small enough to fit it, so that every character takes one cell as Rust counts it (2711 A).
// Every text the page draws passes through here once, as the toolkit makes each element and fragment: a character the
// glass's type lacks is put in a box, which, once placed, measures the character in the type of the place it stands in
// (a drawing's own, say) and shrinks it only where it is wider than a cell there.
import { type ComponentChild, type ComponentChildren, Fragment, type VNode, options } from 'preact';
import { characters } from './characters';

/** The property naming the glass's type (tokens.css). */
const GLASS_FONT = '--font-glass';
/** The size a type is measured at: large, so that a width is measured finely. */
const MEASURED_SIZE = '100px';
/** A character every type draws one cell wide, and the class and property of a lacking character's box (widgets.css). */
const CELL = '0';
const ONE_CELL = 'one-cell';
const CELL_SHARE = '--cell-share';
/** How far a width may differ from a cell's and still be one cell, in pixels at the measured size. */
const SAME_WIDTH = 0.5;
/** A text of the printable characters of the first 128 and line breaks alone, which the glass's type has every one of. */
const PLAIN = /^[\n -~]*$/u;

/** Each character measured in a type, by the type and the character: the share of its size that fits one cell, 1 where
 * it is one cell wide there. A type that has not loaded, or whose faces the page has not yet listed, is measured in the
 * type the system falls back to, so every share is forgotten and measured again whenever a type loads. */
const shares = new Map<string, number>();
const measurer = document.createElement('canvas').getContext('2d');
/** Whether a character was measured since a type last loaded, perhaps before its own type had. */
let isMeasuredSinceLoad = false;

function glassFont(): string {
  return `${MEASURED_SIZE} ${getComputedStyle(document.documentElement).getPropertyValue(GLASS_FONT)}`;
}

/** A character's share of its size that fits one cell of a type: 1 where it is one cell wide there. */
function cellShare(character: string, font: string): number {
  const key = `${font}${character}`;
  const known = shares.get(key);
  if (known !== undefined) {
    return known;
  }
  if (!measurer) {
    return 1;
  }
  isMeasuredSinceLoad = true;
  measurer.font = font;
  const cell = measurer.measureText(CELL).width;
  const width = measurer.measureText(character).width;
  const share = Math.abs(width - cell) < SAME_WIDTH ? 1 : Math.min(1, cell / width);
  shares.set(key, share);
  return share;
}

/** A box placed: its character shrunk to the share of its size that fits one cell of the type it stands in. */
function fitBox(box: HTMLElement | null): void {
  const place = box?.parentElement;
  if (!box || !place) {
    return;
  }
  const style = getComputedStyle(place);
  const share = cellShare(box.textContent, `${style.fontWeight} ${MEASURED_SIZE} ${style.fontFamily}`);
  if (share < 1) {
    box.style.setProperty(CELL_SHARE, String(share));
  }
}

/** A text with each character the glass's type lacks put in its box. */
function fitText(text: string): ComponentChild {
  if (PLAIN.test(text)) {
    return text;
  }
  const font = glassFont();
  const parts: ComponentChild[] = [];
  let run = '';
  for (const character of characters(text)) {
    const share = cellShare(character, font);
    if (share === 1) {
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

/** Puts each character the glass's type lacks in its box, in every text an element or a fragment holds. */
export function fitMissingCharacters(): void {
  const before = options.vnode?.bind(options);
  options.vnode = (vnode: VNode) => {
    if (typeof vnode.type === 'string' || vnode.type === Fragment) {
      const props = vnode.props as { children?: ComponentChildren; class?: string };
      if (props.children !== undefined && props.class !== ONE_CELL) {
        props.children = fitChildren(props.children);
      }
    }
    before?.(vnode);
  };
}

/** Loads the glass's type, and draws the window again, every character measured anew, whenever a type loads after a
 * character was measured, so that every drawing measures each character in its own type however soon it is drawn. */
export function loadGlassFont(drawAgain: () => void): void {
  document.fonts.addEventListener('loadingdone', () => {
    if (isMeasuredSinceLoad) {
      isMeasuredSinceLoad = false;
      shares.clear();
      drawAgain();
    }
  });
  void document.fonts.load(glassFont());
}
