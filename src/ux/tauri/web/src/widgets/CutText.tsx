// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
// A text cut at its right with "…" where it is too long for its place, its whole text under the pointer, as the text UI
// cut a name or the status.
import { CUT_TEXT } from '../classNames';

export function CutText({ text }: { text: string }) {
  return (
    <span class={CUT_TEXT} title={text}>
      {text}
    </span>
  );
}
