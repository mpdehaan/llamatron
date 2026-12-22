// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
// The top bar's parts leaving it as the window narrows, in the order Rust declares (TOP_BAR_LEAVING): every part shows
// while the bar holds them all, and while it does not, the parts of each place in turn leave until the bar's last, the
// clock, ends inside it. Fitted again whenever the bar is drawn, its width changes or the type has loaded; the buttons
// left off are told to Rust whenever they change, so that the keys' cursor skips them (3414 A).
import { useLayoutEffect, useRef } from 'preact/hooks';
import { send } from '../bridge';
import { STRIPE } from '../classNames';
import { type Command, type TopBarPart, TopBarPartKinds, UiUserInputKinds } from '../generated/descriptions';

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

/** Show every leaving part, then take away place after place in order while the bar does not fit; the places taken
 * away. */
function fitBar(bar: HTMLElement, order: TopBarPart[][]): TopBarPart[][] {
  const places = order.map((parts) => parts.flatMap((part) => partElements(bar, part)));
  places.flat().forEach((element) => (element.hidden = false));
  let gone = 0;
  for (const place of places) {
    if (isFitting(bar)) {
      break;
    }
    place.forEach((element) => (element.hidden = true));
    gone += 1;
  }
  return order.slice(0, gone);
}

/** The actions of the buttons last told to Rust as left off the bar, so that the same ones are told once. */
let toldHidden: Command[] = [];

/** Tells Rust the actions of the buttons among the places taken away, where they differ from those last told. */
function tellHidden(gone: TopBarPart[][]): void {
  const actions = gone.flat().flatMap((part) => (part.kind === TopBarPartKinds.Button ? [part.command] : []));
  if (actions.length === toldHidden.length && actions.every((action, at) => action === toldHidden[at])) {
    return;
  }
  toldHidden = actions;
  send({ kind: UiUserInputKinds.HiddenButtons, actions });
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
      tellHidden(fitBar(shown, order));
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
