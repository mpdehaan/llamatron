// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
// How wide a table's column of so many character cells is, in every table on the glass, of a list or of fields.

/** The width of a table's column of so many character cells, rounded up to a whole pixel, so that a text of as many
 * characters in the numbers' type, whose letters the browser places a hair wider than the glass's, still fits whole. */
export function columnWidth(cells: number): string {
  return `round(up, ${cells} * var(--glass-cell), 1px)`;
}
