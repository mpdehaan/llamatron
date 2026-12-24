// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
// How much the page does to show what a key changes, in counts that are the same however busy the computer is.
import { options, type VNode } from 'preact';
import { WINDOW_ID } from '../apply';
import { lastAnswer } from '../bridge';
import { pressKey } from './inputs';
import { painted } from './reading';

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

/** The elements that some changes of the window put on it, with all that is in them. */
function elementsMade(records: MutationRecord[]): number {
  const made = records.flatMap(({ addedNodes }) => [...addedNodes]).filter((node) => node instanceof Element);
  return made.reduce((sum, element) => sum + 1 + element.querySelectorAll('*').length, 0);
}

/** A key pressed: how many elements the page makes until its answer is painted, and those it describes anew by the
 * first of their classes. */
export async function keyWork(key: string): Promise<object> {
  const window = document.getElementById(WINDOW_ID);
  if (!window) {
    return { error: 'the window is not drawn' };
  }
  const described: Record<string, number> = {};
  const records: MutationRecord[] = [];
  const observer = new MutationObserver((changes) => records.push(...changes));
  observer.observe(window, { childList: true, subtree: true });
  const stopCounting = countDescribed(described);
  pressKey(key);
  await lastAnswer;
  await painted();
  stopCounting();
  records.push(...observer.takeRecords());
  observer.disconnect();
  return { elements_made: elementsMade(records), described };
}
