// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
// A text cut with "…" where it is too long for its place, its whole text under the pointer: at its right, or, where
// it contains the path of a file, before the file's name.
import { CUT_PATH, CUT_TEXT } from '../classNames';

/** What a path has between a folder and what is in it, on one system or another. */
const PATH_SEPARATORS = ['/', '\\'];

export function CutText({ text }: { text: string }) {
  return (
    <span class={CUT_TEXT} title={text}>
      {text}
    </span>
  );
}

/** A text whose folders are cut where it has a path, so that the file's name after them shows. */
export function CutPath({ text }: { text: string }) {
  const nameAt = Math.max(...PATH_SEPARATORS.map((separator) => text.lastIndexOf(separator)), 0);
  return (
    <span class={CUT_PATH} title={text}>
      {nameAt > 0 && <span class={CUT_TEXT}>{text.slice(0, nameAt)}</span>}
      <span class={CUT_TEXT}>{text.slice(nameAt)}</span>
    </span>
  );
}
