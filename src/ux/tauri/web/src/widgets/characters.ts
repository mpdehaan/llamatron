// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
// A text's characters as a person sees them, each one cell of the glass's monospace type, however many code units or
// code points it is written in.

const GRAPHEMES = new Intl.Segmenter(undefined, { granularity: 'grapheme' });

/** A text's characters, in order. */
export function characters(text: string): string[] {
  return Array.from(GRAPHEMES.segment(text), (part) => part.segment);
}
