// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
// The marks a drag under way puts on the boxes it touches, one look for every drag (3356 A): the box it came from
// dashed and dim, and a heavy outline on the box it would be dropped on; a move's heavy bar between two boxes is drawn
// by the look that lays the boxes out.
import { LandingKindValues, type UiDragDescription, type UiTargetId } from '../generated/descriptions';

/** The class of the box a drag came from. */
export const DRAG_FROM = 'drag-from';
/** The class of the box a drag would be dropped on. */
export const DRAG_ONTO = 'drag-onto';

/** The classes a box of a target takes from the drag under way, none where nothing is dragged. */
export function dragMarks(target: UiTargetId, drag: UiDragDescription | null): string[] {
  const landing = drag?.landing;
  const isOnto = landing?.target === target && landing.kind === LandingKindValues.Onto;
  return [drag?.from === target && DRAG_FROM, isOnto && DRAG_ONTO].filter(
    (mark): mark is string => typeof mark === 'string',
  );
}
