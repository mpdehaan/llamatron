// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
// A small filled circle in a group of pages' color, standing before the words of a strip of glass: the path's, in the
// color the top bar's stripe shows, but on Arrange in the glass's ink (shell.css), and the sidebar's heading's, in its
// mode's (3394, the user).
import type { PageColor } from './pageColor';

export function ColorDot({ color }: { color: PageColor }) {
  return <span class="color-dot" data-page-color={color} />;
}
