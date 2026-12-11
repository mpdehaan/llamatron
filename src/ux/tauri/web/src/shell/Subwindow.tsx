// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
// A subwindow: a frame over the page, its title above a pane of glass holding one of the looks; one at a time.
import type { SubwindowDescription } from '../generated/descriptions';
import { Look } from '../looks/Look';

export function Subwindow({ subwindow }: { subwindow: SubwindowDescription | null }) {
  if (subwindow?.state !== 'Open') return null;
  return (
    <div class="subwindow">
      <div class="subwindow-title">{subwindow.title}</div>
      <div class="glass">
        <Look page={subwindow.look} />
      </div>
    </div>
  );
}
