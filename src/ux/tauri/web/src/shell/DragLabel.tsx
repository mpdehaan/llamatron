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

/** The label's properties it stands at: the pointer's place in the window. */
const POINTER_X = '--pointer-x';
const POINTER_Y = '--pointer-y';
/** The root's attribute while a drag can land nowhere under the pointer, which shows the pointer that says so. */
export const CANNOT_LAND = 'data-cannot-land';
/** The label's class. */
export const DRAG_LABEL = 'drag-label';

/** The pointer's last place while a press moves, which the label is first drawn at. */
let place: Record<string, string> = {};

/** The label of a drag, where one is drawn, moved to the pointer's place in the window: the properties are written on
 * the label itself, as on the root every element would inherit them and be styled again at each move. */
export function followPointer(event: PointerEvent): void {
  place = { [POINTER_X]: `${event.clientX}px`, [POINTER_Y]: `${event.clientY}px` };
  const label = document.querySelector<HTMLElement>(`.${DRAG_LABEL}`);
  Object.entries(place).forEach(([name, value]) => label?.style.setProperty(name, value));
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
    <div class={DRAG_LABEL} style={place}>
      {drag.icon && <Icon icon={ICON_DRAWINGS[drag.icon]} />}
      <span class="name">{drag.name}</span>
    </div>
  );
}
