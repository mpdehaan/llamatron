// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
// The one frame of every area that scrolls (3387 A): the area, scrolling inside it and nowhere else by the pointer's
// wheel, by dragging its mark's block, and to show the cursor's row whole; and its scroll marks, each shown only where
// the area holds more than it shows that way.
import type { ComponentChildren, CSSProperties, RefObject } from 'preact';
import { useRef } from 'preact/hooks';
import {
  ACROSS_MARK,
  SCROLL_AREA,
  SCROLL_BLOCK,
  SCROLL_FRAME,
  SCROLL_MARK,
  type UiScrolling,
  useScrollFrame,
} from './scrolling';

/** The thin track beside an area that scrolls up and down, or under one that scrolls across, with the block on it
 * showing where the area stands. */
function ScrollMark({ isAcross = false }: { isAcross?: boolean }) {
  return (
    <div class={isAcross ? `${SCROLL_MARK} ${ACROSS_MARK}` : SCROLL_MARK}>
      <div class={SCROLL_BLOCK} />
    </div>
  );
}

/** What a frame or its area is drawn with beside its own class: its kind's class, its measures, and what the page
 * reads from it. */
type UiDrawnWith = { class: string; style?: CSSProperties; [data: `data-${string}`]: string | undefined };

interface UiScrollFrameProps extends UiScrolling {
  frame: UiDrawnWith;
  area?: UiDrawnWith;
  /** The area itself, where what holds the frame measures it. */
  areaRef?: RefObject<HTMLDivElement | null>;
  /** Whether the area scrolls across too, a mark under it. */
  canScrollAcross?: boolean;
  /** What stands in the frame behind the area. */
  behind?: ComponentChildren;
  children: ComponentChildren;
}

export function ScrollFrame(props: UiScrollFrameProps) {
  const { frame, area, areaRef, canScrollAcross = false, behind, children, ...scrolling } = props;
  const ownRef = useRef<HTMLDivElement>(null);
  const shownRef = areaRef ?? ownRef;
  const frameRef = useScrollFrame(shownRef, scrolling);
  return (
    <div {...frame} class={`${frame.class} ${SCROLL_FRAME}`} ref={frameRef}>
      {behind}
      <div {...area} class={area ? `${SCROLL_AREA} ${area.class}` : SCROLL_AREA} ref={shownRef}>
        {children}
      </div>
      <ScrollMark />
      {canScrollAcross && <ScrollMark isAcross />}
    </div>
  );
}
