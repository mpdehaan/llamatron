// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
// A fixed number of rows with a box drawn round them, scrolling inside it.
import type { ComponentChildren } from 'preact';
import type { UiTargetId } from '../generated/descriptions';
import { ScrollFrame } from './ScrollFrame';
import { SCROLL_BOX } from './scrolling';

export function ScrollBox({
  rows,
  cursor,
  children,
}: {
  rows: number;
  cursor: UiTargetId | null;
  children: ComponentChildren;
}) {
  return (
    <ScrollFrame frame={{ class: SCROLL_BOX, style: { '--shown-rows': rows } }} cursor={cursor}>
      {children}
    </ScrollFrame>
  );
}
