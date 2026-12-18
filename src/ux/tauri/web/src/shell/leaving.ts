// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
// The top bar's parts leaving it as the window narrows, in the order Rust declares (TOP_BAR_LEAVING): every part shows
// while the bar holds them all, and while it does not, the parts of each place in turn leave until the bar's last, the
// clock, ends inside it. Fitted again whenever the bar is drawn, its width changes or the type has loaded.
import { useLayoutEffect, useRef } from 'preact/hooks';
import { type TopBarPart, TopBarPartKinds } from '../generated/descriptions';

/** The class of the stripe that holds the status (TopBar.tsx). */
const STRIPE = 'stripe';
/** A little room for the engine's fractions of a pixel, in pixels. */
const ROUNDING = 1;

/** The elements a part is drawn as on the bar: the stripe, or each element of a command's button. */
function partElements(bar: HTMLElement, part: TopBarPart): HTMLElement[] {
  switch (part.kind) {
    case TopBarPartKinds.Stripe:
      return [...bar.querySelectorAll<HTMLElement>(`:scope > .${STRIPE}`)];
    case TopBarPartKinds.Button:
      return [...bar.querySelectorAll<HTMLElement>(`[data-action="${part.command}"]`)];
  }
}

/** Whether the bar's last part ends inside the bar's room, before its padding at the right. */
function isFitting(bar: HTMLElement): boolean {
  const last = bar.lastElementChild?.getBoundingClientRect();
  const room = bar.getBoundingClientRect().right - Number.parseFloat(getComputedStyle(bar).paddingRight);
  return !last || last.right <= room + ROUNDING;
}

/** Show every leaving part, then take away place after place in order while the bar does not fit. */
function fitBar(bar: HTMLElement, order: TopBarPart[][]): void {
  const places = order.map((parts) => parts.flatMap((part) => partElements(bar, part)));
  places.flat().forEach((element) => (element.hidden = false));
  for (const place of places) {
    if (isFitting(bar)) {
      return;
    }
    place.forEach((element) => (element.hidden = true));
  }
}

/** The reference for the top bar, whose parts leave in the order given while it does not fit. */
export function useLeavingParts<Bar extends HTMLElement>(order: TopBarPart[][] | undefined) {
  const bar = useRef<Bar>(null);
  useLayoutEffect(() => {
    const shown = bar.current;
    if (!shown || !order) {
      return undefined;
    }
    const fit = () => {
      fitBar(shown, order);
    };
    fit();
    void document.fonts.ready.then(fit);
    const watcher = new ResizeObserver(fit);
    watcher.observe(shown);
    return () => {
      watcher.disconnect();
    };
  });
  return bar;
}
