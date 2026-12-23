// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
// The color of the page shown, which the top bar's stripe and the circle starting the path both show (3394): a details
// page's group's, as Rust declares it, else Arrange's own grid's, the window's own gray, which belongs to no group.
import { type PageGroup, type UiPageDescription, UiPageDescriptionLooks } from '../generated/descriptions';

/** The color of Arrange's own grid, under every page (tokens.css). */
export const HOME = 'Home';

export type PageColor = PageGroup | typeof HOME;

export function shownColor(page: UiPageDescription | null): PageColor {
  return page?.look === UiPageDescriptionLooks.Details ? page.color : HOME;
}
