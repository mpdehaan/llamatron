// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
// The text of a heading that folds, its open or folded mark at its start in an element of its own, which the style sheet
// draws about as tall as the heading's letters.
import type { UiTargetId } from '../generated/descriptions';

/** The class of a heading's open or folded mark. */
export const FOLD_MARK = 'fold-mark';

/** A text whose mark, where it starts with one, is drawn as a fold mark, a target of its own where it has one. */
export function MarkedText({ text, mark, target }: { text: string; mark: string | null; target?: UiTargetId }) {
  if (mark === null || !text.startsWith(mark)) {
    return <>{text}</>;
  }
  return (
    <>
      <span class={FOLD_MARK} data-target={target}>
        {mark}
      </span>
      {text.slice(mark.length)}
    </>
  );
}
