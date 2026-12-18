// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
// The label on the pointer while a drag is under way, one for every drag, Arrange's and the sidebar's (3356 A): the
// carried thing's icon, where it has one, and its name, in a box drawn on the glass beside the pointer. It takes no
// pointer, so that what lies under the pointer is what lies under the label. While the drag can land nowhere under the
// pointer, the pointer says it cannot.
import { useEffect } from 'preact/hooks';
import type { UiDragDescription } from '../generated/descriptions';
import { ICON_DRAWINGS, Icon } from '../icons';

/** The properties of the page's root the label stands at: the pointer's place in the window. */
const POINTER_X = '--pointer-x';
const POINTER_Y = '--pointer-y';
/** The root's attribute while a drag can land nowhere under the pointer, which shows the pointer that says so. */
export const CANNOT_LAND = 'data-cannot-land';
/** The label's class. */
export const DRAG_LABEL = 'drag-label';

/** The pointer's place in the window, where the label of a drag stands. */
export function followPointer(event: PointerEvent): void {
  const root = document.documentElement.style;
  root.setProperty(POINTER_X, `${event.clientX}px`);
  root.setProperty(POINTER_Y, `${event.clientY}px`);
}

export function DragLabel({ drag }: { drag: UiDragDescription | null }) {
  const cannotLand = drag !== null && drag.landing === null;
  useEffect(() => {
    document.documentElement.toggleAttribute(CANNOT_LAND, cannotLand);
  }, [cannotLand]);
  if (!drag) {
    return null;
  }
  return (
    <div class={DRAG_LABEL}>
      {drag.icon && <Icon icon={ICON_DRAWINGS[drag.icon]} />}
      <span class="name">{drag.name}</span>
    </div>
  );
}
