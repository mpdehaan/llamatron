// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
// The line of the moment playing, glowing, slid across by the lights: over a tab box's drawings of steps, one unbroken
// line from the top of the first drawing's rows of steps to the foot of the last, crossing every section's heading and
// every drawing between, placed on the tab box's own dots; and on Arrange, across the picture of each clip that plays
// once a pass, a box filled for each pass of a clip of a set number, and the bar at the foot of a scene's header.
import { useLayoutEffect, useRef } from 'preact/hooks';

import type { UiLightId } from '../generated/descriptions';

/** The class of the play head's element, which the lights find, and the style sheet's token of the dot across it is
 * slid to. */
export const PLAY_HEAD_CLASS = 'play-head';
export const PLAY_HEAD_DOT_TOKEN = '--play-head-dot';
/** The attribute of a part of a box on Arrange that shows how much of it has played, naming the light whose reading
 * says so, and the style sheet's token of that share; the attribute of how many passes a clip plays, a sweep across it
 * for each; and the class of a clip's boxes, one a pass, with the token of how many are filled. */
export const PLAY_HEAD_LIGHT_ATTRIBUTE = 'data-play-head-light';
export const PLAY_HEAD_SHARE_TOKEN = '--play-head-share';
export const PASSES_ATTRIBUTE = 'data-passes';
export const PASSES_CLASS = 'passes';
export const PASSED_TOKEN = '--passed';
/** The attributes a drawing's layer of shapes carries where the line can stand down it: its first and last dot down. */
export const PLAY_HEAD_TOP_ATTRIBUTE = 'data-play-head-top';
export const PLAY_HEAD_BOTTOM_ATTRIBUTE = 'data-play-head-bottom';
/** The class of a section's heading, which the line crosses. */
export const SECTION_HEADING_CLASS = 'section-heading';

/** The pixels down from the box's top and across from its left a rectangle stands at, as the box scrolls with it. */
function offsetIn(box: HTMLElement, rect: DOMRect) {
  const outer = box.getBoundingClientRect();
  return { top: rect.top - outer.top + box.scrollTop, left: rect.left - outer.left + box.scrollLeft };
}

/** Places the line in its box: across, at the dots' left edge of the first drawing it crosses; down, from the first
 * drawing's first dot it can stand on to the lower of the last drawing's last such dot and the last heading's foot. */
function placePlayHead(line: HTMLElement): void {
  const box = line.parentElement;
  const layers = box ? [...box.querySelectorAll<SVGSVGElement>(`[${PLAY_HEAD_TOP_ATTRIBUTE}]`)] : [];
  const first = layers.at(0);
  const last = layers.at(-1);
  if (!box || !first || !last) {
    return;
  }
  const pixelsADot = (layer: SVGSVGElement) => layer.getBoundingClientRect().height / layer.viewBox.baseVal.height;
  const dotAt = (layer: SVGSVGElement, attribute: string) => {
    const at = offsetIn(box, layer.getBoundingClientRect());
    return { ...at, top: at.top + Number(layer.getAttribute(attribute)) * pixelsADot(layer) };
  };
  const start = dotAt(first, PLAY_HEAD_TOP_ATTRIBUTE);
  const headings = [...box.querySelectorAll<HTMLElement>(`.${SECTION_HEADING_CLASS}`)];
  const feet = headings.map((heading) => {
    const rect = heading.getBoundingClientRect();
    return offsetIn(box, rect).top + rect.height;
  });
  const foot = Math.max(dotAt(last, PLAY_HEAD_BOTTOM_ATTRIBUTE).top, ...feet);
  line.style.top = `${start.top}px`;
  line.style.left = `${start.left}px`;
  line.style.height = `${foot - start.top}px`;
}

/** The line, shown only while the lights place it; placed again after every drawing of the page, as a section opened
 * or closed or the glass's room changed moves what it crosses. */
export function PlayHead() {
  const line = useRef<HTMLDivElement>(null);
  useLayoutEffect(() => {
    if (line.current) {
      placePlayHead(line.current);
    }
  });
  return <div class={PLAY_HEAD_CLASS} ref={line} />;
}

/** What moves on a clip as it plays: the line that sweeps across its picture once a pass, shown only while its light's
 * reading places it, a layer as wide as the picture slid by the share of the pass played; and where it plays a set
 * number of passes, a box for each, filled once it has begun. */
export function ClipPlayHead({ light, passes }: { light: UiLightId; passes: number }) {
  const place = { [PLAY_HEAD_LIGHT_ATTRIBUTE]: light, [PASSES_ATTRIBUTE]: passes };
  return (
    <>
      <span class="clip-sweep" {...place} />
      {passes > 0 && <span class={PASSES_CLASS} {...place} style={{ '--passes': passes }} />}
    </>
  );
}

/** The bar along the foot of a scene's header, shown while the scene plays, filled by the share of it played. */
export function SceneBar({ light }: { light: UiLightId }) {
  return (
    <span class="scene-bar">
      <span class="scene-bar-fill" {...{ [PLAY_HEAD_LIGHT_ATTRIBUTE]: light }} />
    </span>
  );
}
