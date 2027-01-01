// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
// The marks a drag under way puts on the boxes it touches, one look for every drag (3356 A): the box it came from
// dashed and dim, and a heavy outline on the box it would be dropped on; a move's heavy bar between two boxes is drawn
// by the look that lays the boxes out.
import { CURSOR } from '../classNames';
import {
  type LandingKind,
  LandingKindValues,
  type UiDragDescription,
  type UiTargetId,
} from '../generated/descriptions';

/** The class of the box a drag came from. */
export const DRAG_FROM = 'drag-from';
/** The class of the box a drag would be dropped on. */
export const DRAG_ONTO = 'drag-onto';

/** The class of a move's or an insertion's bar; of one across a row; and of one down between two things of a row. */
export const LANDING_BAR = 'landing-bar';
export const ACROSS = 'across';
export const DOWN = 'down';

/** How a drag would land beside the box of a target, before it or after it, where its bar stands on the box's edge;
 * none where it would land elsewhere or onto the box. */
export function landingBeside(target: UiTargetId, drag: UiDragDescription | null): LandingKind | null {
  const landing = drag?.landing;
  return landing?.target === target && landing.kind !== LandingKindValues.Onto ? landing.kind : null;
}

/** The drag under way as a part of a page with these targets draws it: none where it touches none of them, so that the
 * part is drawn again only for a drag that marks it. */
export function dragOf(targets: UiTargetId[], drag: UiDragDescription | null): UiDragDescription | null {
  const touched = [drag?.from, drag?.landing?.target];
  return targets.some((target) => touched.includes(target)) ? drag : null;
}

/** The classes a box of a target takes from the drag under way, none where nothing is dragged. */
export function dragMarks(target: UiTargetId, drag: UiDragDescription | null): string[] {
  const landing = drag?.landing;
  const isOnto = landing?.target === target && landing.kind === LandingKindValues.Onto;
  return [drag?.from === target && DRAG_FROM, isOnto && DRAG_ONTO].filter(
    (mark): mark is string => typeof mark === 'string',
  );
}

/** The classes that mark the box of a target: lit where the cursor is on it, and marked where a drag touches it.
 * Given to a box as one text, so that a box whose marks and description are those drawn before is not drawn again. */
export function boxMarks(target: UiTargetId, cursor: UiTargetId | null, drag: UiDragDescription | null): string {
  return [target === cursor && CURSOR, ...dragMarks(target, drag)].filter(Boolean).join(' ');
}
