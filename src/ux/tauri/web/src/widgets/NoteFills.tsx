// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
// What fills a note other than plain ink: lines at 45 degrees inside a note of a pattern compared with the one shown,
// the same lines in the light color of the glass inside a note that many tracks of a scene play, and dots inside a note
// that does not always play. Each is drawn in the glass's pixels whatever the dots of the layer
// it fills a box of are, so that the lines stay at 45 degrees and the dots stay round.
import type { ComponentChildren } from 'preact';
import { useLayoutEffect, useRef } from 'preact/hooks';

import { HALF, TWICE } from './sheet';

const NOTE_HATCH_ID = 'note-hatch';
const MANY_HATCH_ID = 'many-hatch';
const NOTE_DOTS_ID = 'note-dots';
/** What fills a box with the lines of either kind, and with the dots, as the document names them. */
export const NOTE_HATCH = `url(#${NOTE_HATCH_ID})`;
export const MANY_HATCH = `url(#${MANY_HATCH_ID})`;
export const NOTE_DOTS = `url(#${NOTE_DOTS_ID})`;

/** The pixels between two lines, across and down, and past the edges of the square they repeat in. */
const SPACING = 7;
const PAST = 1;
/** One line from the square's foot to its top, and the ends of its neighbors at the two other corners. */
const LINES = [
  `M0 ${SPACING}L${SPACING} 0`,
  `M${-PAST} ${PAST}L${PAST} ${-PAST}`,
  `M${SPACING - PAST} ${SPACING + PAST}L${SPACING + PAST} ${SPACING - PAST}`,
].join('');

/** The pixels between the middles of two dots, across and down, and a dot's radius. */
const DOT_SPACING = 5;
const DOT_RADIUS = 1.6;
/** The glass around a dot: the square each dot repeats in, with the dot cut out of it. */
const AROUND_DOT = [
  `M0 0H${DOT_SPACING}V${DOT_SPACING}H0Z`,
  `M${DOT_SPACING * HALF - DOT_RADIUS} ${DOT_SPACING * HALF}`,
  `a${DOT_RADIUS} ${DOT_RADIUS} 0 1 0 ${TWICE * DOT_RADIUS} 0`,
  `a${DOT_RADIUS} ${DOT_RADIUS} 0 1 0 ${-TWICE * DOT_RADIUS} 0Z`,
].join('');

/** Gives a fill's square the layer's pixels for its measure, as the layer's dots are not as wide as they are tall. */
function scaleToPixels(fill: SVGPatternElement): void {
  const layer = fill.ownerSVGElement;
  if (!layer) {
    return;
  }
  const { width, height } = layer.getBoundingClientRect();
  const { width: dotsAcross, height: dotsDown } = layer.viewBox.baseVal;
  fill.setAttribute('patternTransform', `scale(${dotsAcross / width} ${dotsDown / height})`);
}

/** A square of so many pixels that repeats inside the boxes it fills. */
function Fill({ id, side, children }: { id: string; side: number; children: ComponentChildren }) {
  const fill = useRef<SVGPatternElement>(null);
  useLayoutEffect(() => {
    if (fill.current) {
      scaleToPixels(fill.current);
    }
  });
  return (
    <pattern id={id} ref={fill} patternUnits="userSpaceOnUse" width={side} height={side}>
      {children}
    </pattern>
  );
}

export function NoteFills() {
  return (
    <defs>
      <Fill id={NOTE_HATCH_ID} side={SPACING}>
        <path class="hatch-line" d={LINES} />
      </Fill>
      <Fill id={MANY_HATCH_ID} side={SPACING}>
        <path class="hatch-line is-light" d={LINES} />
      </Fill>
      <Fill id={NOTE_DOTS_ID} side={DOT_SPACING}>
        <path class="around-dot" d={AROUND_DOT} />
      </Fill>
    </defs>
  );
}
