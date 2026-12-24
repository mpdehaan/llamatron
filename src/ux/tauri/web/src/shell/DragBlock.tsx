// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
// The block on the pointer while a drag is under way, one for every drag, Arrange's and the sidebar's (3356 A), the
// size of what is dragged: a copy of the box of Arrange it came from; a clip of Arrange for an item of the sidebar's,
// its icon where a clip's play sign is, its name and a pattern's picture; a box of the icon and the name, as large as
// the row it came from; for a whole box of settings, its name alone, as high as the box's heading and as wide as
// the name, so that the outline of the box it would swap with is seen around it; or, for an item of the sidebar's over
// a field that takes it, its icon and name, as high as its row, under the pointer and right of it, so that the outline
// of the field is seen. It is made once for each of these looks, and then only moved. The glass shows through it, so
// that the place it would land on is seen, and it takes no pointer, so that what lies under the pointer is what lies
// under the block. While the drag can land nowhere under the pointer, the pointer says it cannot.
import { memo } from 'preact/compat';
import { useEffect, useLayoutEffect, useRef } from 'preact/hooks';
import { CURSOR } from '../classNames';
import {
  type ClipPicture as Picture,
  type Icon as IconName,
  type UiDragDescription,
  type UiDragLook,
  UiDragLookKinds,
  type UiTargetId,
} from '../generated/descriptions';
import { ICON_DRAWINGS, Icon } from '../icons';
import { ClipPicture } from '../widgets/ClipPicture';
import { DRAG_FROM } from '../widgets/dragMarks';
import { TILE_HEAD } from '../widgets/PartTiles';
import { placesOf } from './shownGlass';
import { typeSizeStyle } from './typeSize';

/** The root's attribute while a drag can land nowhere under the pointer, which shows the pointer that says so. */
export const CANNOT_LAND = 'data-cannot-land';
/** The block's class. */
export const DRAG_BLOCK = 'drag-block';
/** The boxes of Arrange's grid, and one of its clips' places, whose size a clip on the pointer takes. */
const ARRANGE_BOXES = '.arrange-frame > .arrange-grid > *';
export const CLIP_PLACE = '.arrange-frame > .arrange-grid > .clip-cell:not(.add, .add-row)';
/** A box of settings of a page, which a drag from a field in it moves whole, such as an effect's. */
export const SETTINGS_BOX = '.box';
/** What a copy of a box leaves behind: the marks of the cursor, of the drag and of its column's place on the grid; and
 * the attributes by which the page finds the box itself. */
const LEFT_BEHIND = [CURSOR, DRAG_FROM, 'drums-start', 'before-drums'];
const FOUND_BY = ['data-target', 'data-light'];

const HALF = 0.5;

/** A place in the window, in pixels from its upper left. */
type Place = { x: number; y: number };

/** Where the press a drag may come from began, where the pointer is now, and how far into the block it is. */
let pressed: Place = { x: 0, y: 0 };
let pointer: Place = pressed;
let intoBlock: Place = pressed;

function placeOf(event: PointerEvent): Place {
  return { x: event.clientX, y: event.clientY };
}

/** Places the block at the pointer, moved by the compositor alone. */
function standAtPointer(block: HTMLElement): void {
  block.style.transform = `translate(${pointer.x - intoBlock.x}px, ${pointer.y - intoBlock.y}px)`;
}

/** The place of a press, which a drag's block is first drawn at. */
export function startAtPointer(event: PointerEvent): void {
  pressed = placeOf(event);
  pointer = pressed;
}

/** The block of a drag, where one is drawn, moved to the pointer's place in the window. */
export function followPointer(event: PointerEvent): void {
  pointer = placeOf(event);
  const block = document.querySelector<HTMLElement>(`.${DRAG_BLOCK}`);
  if (block) {
    standAtPointer(block);
  }
}

/** The box on the window that a drag of a look marks for a target: the box of Arrange's grid where one has it, the box
 * of settings around a field where the drag moves such boxes, else the thing itself. */
export function boxOfPlace(target: UiTargetId | null, look: UiDragLook['kind']): HTMLElement | null {
  const found = placesOf(target);
  const outermost = found[0] ?? null;
  if (look === UiDragLookKinds.NamedBox) {
    return outermost?.closest<HTMLElement>(SETTINGS_BOX) ?? outermost;
  }
  return found.find((each) => each.matches(ARRANGE_BOXES)) ?? outermost;
}

/** A copy of a box of Arrange as it looks, with nothing the page would find the box by. */
function copyOf(box: HTMLElement): HTMLElement {
  const copy = box.cloneNode(true) as HTMLElement;
  [copy, ...copy.querySelectorAll<HTMLElement>('*')].forEach((part) => {
    part.classList.remove(...LEFT_BEHIND);
    FOUND_BY.forEach((attribute) => {
      part.removeAttribute(attribute);
    });
  });
  return copy;
}

/** The heading of a tile, or of a box of settings, which is the place that names it. */
const headingOf = (place: HTMLElement | undefined) =>
  place?.querySelector<HTMLElement>(`.${TILE_HEAD}`) ?? place ?? null;

/** The thing of the window whose size the block takes: a clip of Arrange for an item of the sidebar's, the heading of a
 * box of settings, the row of an item over a field, and else the thing dragged. */
function sizedAs(look: UiDragLook['kind'], from: UiTargetId | null): HTMLElement | null {
  switch (look) {
    case UiDragLookKinds.AsAClip:
      return document.querySelector<HTMLElement>(CLIP_PLACE);
    case UiDragLookKinds.NamedBox:
    case UiDragLookKinds.NameAtCorner:
      return headingOf(placesOf(from)[0]);
    case UiDragLookKinds.AsItsBox:
    case UiDragLookKinds.Named:
      return boxOfPlace(from, look);
  }
}

/** The block's size and what of it is at the pointer: as large as what it was made from and pressed where that was; or
 * as large as a clip of Arrange, or as high as a heading and as wide as its name, its middle at the pointer; or as high
 * as its row and as wide as its name, its corner there. */
function placeBlock(block: HTMLElement, look: UiDragLook['kind'], from: UiTargetId | null): void {
  const thing = sizedAs(look, from);
  const isAtCorner = look === UiDragLookKinds.NameAtCorner;
  const isNameWide = isAtCorner || look === UiDragLookKinds.NamedBox;
  if (thing) {
    const { left, top, width, height } = thing.getBoundingClientRect();
    Object.assign(block.style, { width: isNameWide ? 'max-content' : `${width}px`, height: `${height}px` });
    intoBlock = { x: pressed.x - left, y: pressed.y - top };
  }
  if (isAtCorner) {
    intoBlock = { x: 0, y: 0 };
  } else if (isNameWide || look === UiDragLookKinds.AsAClip) {
    intoBlock = { x: block.offsetWidth * HALF, y: block.offsetHeight * HALF };
  }
  if (thing && look === UiDragLookKinds.AsItsBox) {
    block.replaceChildren(copyOf(thing));
  }
  standAtPointer(block);
}

/** What the block shows: a clip's parts, or its icon and its name; nothing where it is a copy. */
function BlockLook({ look, icon, name, picture }: Pick<Shown, 'look' | 'icon' | 'name' | 'picture'>) {
  const drawing = icon && <Icon icon={ICON_DRAWINGS[icon]} />;
  switch (look) {
    case UiDragLookKinds.AsItsBox:
      return null;
    case UiDragLookKinds.AsAClip:
      return (
        <div class="clip-cell playable">
          <span class="play-button">{drawing}</span>
          <span class="line">
            <span class="name">{name}</span>
          </span>
          {picture && <ClipPicture picture={picture} />}
        </div>
      );
    case UiDragLookKinds.Named:
    case UiDragLookKinds.NamedBox:
    case UiDragLookKinds.NameAtCorner:
      return (
        <div class={look === UiDragLookKinds.NameAtCorner ? 'named at-corner' : 'named'}>
          {drawing}
          <span class="name">{name}</span>
        </div>
      );
  }
}

type Shown = {
  look: UiDragLook['kind'];
  icon: IconName | null;
  name: string;
  picture: Picture | null;
  from: UiTargetId | null;
  typeSize: number;
};

/** The block, drawn once for a drag and each look it takes, whose other steps change where it would land alone. */
const Block = memo(({ from, typeSize, ...shown }: Shown) => {
  const box = useRef<HTMLDivElement>(null);
  const { look } = shown;
  useLayoutEffect(() => {
    if (box.current) {
      placeBlock(box.current, look, from);
    }
  }, [look, from]);
  return (
    <div class={`${DRAG_BLOCK} arrange-grid`} style={typeSizeStyle(typeSize)} ref={box}>
      <BlockLook {...shown} />
    </div>
  );
});

/** The drag under way, the pictures of the patterns Arrange's clips show, by the patterns' names, and the size of the
 * page's type, in percent. */
type UiDragShown = {
  drag: UiDragDescription | null;
  pictures: Record<string, Picture>;
  typeSize: number;
};

export function DragBlock({ drag, pictures, typeSize }: UiDragShown) {
  const cannotLand = drag !== null && drag.landing === null;
  useEffect(() => {
    document.documentElement.toggleAttribute(CANNOT_LAND, cannotLand);
  }, [cannotLand]);
  if (!drag) {
    return null;
  }
  const { look, icon, name, from } = drag;
  const pattern = look.kind === UiDragLookKinds.AsAClip ? look.picture : null;
  const picture = pattern === null ? null : (pictures[pattern] ?? null);
  return <Block look={look.kind} icon={icon} name={name} picture={picture} from={from} typeSize={typeSize} />;
}
