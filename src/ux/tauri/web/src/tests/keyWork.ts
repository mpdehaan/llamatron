// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
// How much the page does to show what a key changes, in counts that are the same however busy the computer is.
import { options, type VNode } from 'preact';
import { WINDOW_ID } from '../apply';
import { lastAnswer } from '../bridge';
import { CURSOR } from '../classNames';
import { shownGlass } from '../shell/shownGlass';
import { pressKey } from './inputs';
import { painted } from './reading';

/** What the style of a box says whose inside changes neither its size nor the layout outside it. */
const CONTAINED = 'size layout';

/** The elements the page describes anew, whether or not anything of them changed, counted by the first of their
 * classes until the answer is called. */
function countDescribed(described: Record<string, number>): () => void {
  const before = options.vnode?.bind(options);
  options.vnode = (node: VNode) => {
    const { class: classes } = node.props as { class?: unknown };
    const first = typeof classes === 'string' ? classes.split(' ')[0] : undefined;
    if (typeof node.type === 'string' && first) {
      described[first] = (described[first] ?? 0) + 1;
    }
    before?.(node);
  };
  return () => {
    options.vnode = before;
  };
}

/** The times the page measures a canvas after it gave one another size, each of which lays the page out again, counted
 * until the answer is called. */
function countCanvasesMeasuredApart(work: { measured_apart: number }): () => void {
  const measure = window.getComputedStyle.bind(window);
  const observer = new MutationObserver(() => undefined);
  observer.observe(document, { attributeFilter: ['width', 'height'], subtree: true });
  window.getComputedStyle = (element, part) => {
    if (element instanceof HTMLCanvasElement && observer.takeRecords().length > 0) {
      work.measured_apart += 1;
    }
    return measure(element, part);
  };
  return () => {
    window.getComputedStyle = measure;
    observer.disconnect();
  };
}

/** The elements that some changes of the window put on it, with all that is in them. */
function elementsMade(records: MutationRecord[]): number {
  const made = records.flatMap(({ addedNodes }) => [...addedNodes]).filter((node) => node instanceof Element);
  return made.reduce((sum, element) => sum + 1 + element.querySelectorAll('*').length, 0);
}

/** How many elements the browser lays out again where the one the cursor is on changes: those in the nearest box that
 * nothing in it changes the size of or the layout outside of, or the whole window. */
function laidOutWithCursor(window: HTMLElement): number {
  let box = shownGlass()?.querySelector(`.${CURSOR}`)?.parentElement ?? window;
  while (box !== window && getComputedStyle(box).contain !== CONTAINED) {
    box = box.parentElement ?? window;
  }
  return box.querySelectorAll('*').length;
}

/** A key pressed: how many elements the page makes until its answer is painted, those it describes anew by the first of
 * their classes, the times it measures a canvas after it gave one another size, how many elements the window has, and how
 * many of them are laid out again where the one the cursor is on changes. */
export async function keyWork(key: string): Promise<object> {
  const window = document.getElementById(WINDOW_ID);
  if (!window) {
    return { error: 'the window is not drawn' };
  }
  const described: Record<string, number> = {};
  const records: MutationRecord[] = [];
  const observer = new MutationObserver((changes) => records.push(...changes));
  observer.observe(window, { childList: true, subtree: true });
  const canvases = { measured_apart: 0 };
  const stops = [countDescribed(described), countCanvasesMeasuredApart(canvases)];
  pressKey(key);
  await lastAnswer;
  await painted();
  stops.forEach((stop) => {
    stop();
  });
  records.push(...observer.takeRecords());
  observer.disconnect();
  return {
    elements_made: elementsMade(records),
    described,
    ...canvases,
    elements_shown: window.querySelectorAll('*').length,
    laid_out_with_cursor: laidOutWithCursor(window),
  };
}
