// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
// The color of what opens over the window's glass: a dialog has the color that the paint roller has not chosen, and one
// over another dialog flips back, so that each differs from what is behind it.
import {
  type GlassColor,
  GlassColorValues,
  type UiSubwindowDescription,
  UiSubwindowDescriptionStates,
} from '../generated/descriptions';

/** The color of a dialog that opens over a color. */
export function colorOver(color: GlassColor): GlassColor {
  return color === GlassColorValues.Green ? GlassColorValues.Blue : GlassColorValues.Green;
}

/** The color in front: that of the question or the dialog open, or the window's own where none is. */
export function frontColor(subwindow: UiSubwindowDescription | null | undefined, windowColor: GlassColor): GlassColor {
  return subwindow?.state === UiSubwindowDescriptionStates.Open
    ? frontColor(subwindow.question, colorOver(windowColor))
    : windowColor;
}
