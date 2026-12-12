// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
// A subwindow: a dialog boxed inside the page's glass over the glass dimmed, so that the window stays one piece of
// hardware, its title above a pane of glass holding one of the looks; or a dropdown, a list on glass of its own
// standing just below the thing it opened from, or above it where there is more room there, the page under it left
// as it was. One at a time.
import { useLayoutEffect, useRef } from 'preact/hooks';
import type { SubwindowDescription } from '../generated/descriptions';
import { Look } from '../looks/Look';
import { List } from '../looks/List';

export function Subwindow({ subwindow }: { subwindow: SubwindowDescription | null }) {
  if (subwindow?.state !== 'Open') return null;
  return (
    <div class="subwindow-shade">
      <div class="subwindow">
        <div class="subwindow-title">{subwindow.title}</div>
        <div class="glass">
          <Look page={subwindow.look} />
        </div>
      </div>
    </div>
  );
}

/** The thing a dropdown opened from, by its target: the last drawn with it, as the page shown stands over Arrange's
 * glass, whose targets the page's may repeat; none on a glass leaving. */
export function anchorOf(target: number | string): Element | null {
  const drawn = [...document.querySelectorAll(`[data-target="${target}"]`)].filter((each) => !each.closest('.leaving'));
  return drawn[drawn.length - 1] ?? null;
}

/** The anchor's box handed to the style sheet, which places the dropdown from it; the dropdown goes above where the
 * room below cannot hold it and the room above is larger. */
function place(dropdown: HTMLElement, anchor: Element): void {
  const box = anchor.getBoundingClientRect();
  const below = window.innerHeight - box.bottom;
  const isAbove = dropdown.scrollHeight > below && box.top > below;
  dropdown.dataset.side = isAbove ? 'above' : 'below';
  const at = { left: box.left, top: box.top, bottom: box.bottom, width: box.width, room: isAbove ? box.top : below };
  for (const [name, pixels] of Object.entries(at)) dropdown.style.setProperty(`--anchor-${name}`, `${pixels}px`);
}

export function Dropdown({ subwindow }: { subwindow: SubwindowDescription | null }) {
  const frame = useRef<HTMLDivElement>(null);
  const anchor = subwindow?.state === 'Dropdown' ? subwindow.anchor : null;
  useLayoutEffect(() => {
    const found = anchor === null ? null : anchorOf(anchor);
    if (frame.current && found) place(frame.current, found);
  });
  if (subwindow?.state !== 'Dropdown') return null;
  return (
    <div class="dropdown" ref={frame} data-anchor={subwindow.anchor}>
      <List list={subwindow.list} />
    </div>
  );
}
