// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
// The size of the page's type, given to the page's glass and to a dragged block alone, each as a style of its own, so
// that a change of it works out again the style of what is on them and of nothing else in the window.

/** The property the style sheet reads the size from, as a share of the size its tokens declare (tokens.css). */
const GLASS_SCALE = '--page-glass-scale';
/** The size the tokens declare, in percent. */
export const DECLARED_TYPE_SIZE = 100;

/** The style of an element whose type is a size in percent. */
export function typeSizeStyle(percent: number) {
  return { [GLASS_SCALE]: percent / DECLARED_TYPE_SIZE };
}
