// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
// The lines at 45 degrees inside a note of a pattern compared with the one shown, drawn in the glass's pixels whatever
// the dots of the layer it fills a box of are, so that they stay at 45 degrees.
import { useLayoutEffect, useRef } from 'preact/hooks';

const NOTE_HATCH_ID = 'note-hatch';
/** What fills a box with the lines, as the document names it. */
export const NOTE_HATCH = `url(#${NOTE_HATCH_ID})`;

/** The pixels between two lines, across and down, and past the edges of the square they repeat in. */
const SPACING = 7;
const PAST = 1;
/** One line from the square's foot to its top, and the ends of its neighbors at the two other corners. */
const LINES = [
  `M0 ${SPACING}L${SPACING} 0`,
  `M${-PAST} ${PAST}L${PAST} ${-PAST}`,
  `M${SPACING - PAST} ${SPACING + PAST}L${SPACING + PAST} ${SPACING - PAST}`,
].join('');

/** Gives the square the layer's pixels for its measure, as the layer's dots are not as wide as they are tall. */
function scaleToPixels(hatch: SVGPatternElement): void {
  const layer = hatch.ownerSVGElement;
  if (!layer) {
    return;
  }
  const { width, height } = layer.getBoundingClientRect();
  const { width: dotsAcross, height: dotsDown } = layer.viewBox.baseVal;
  hatch.setAttribute('patternTransform', `scale(${dotsAcross / width} ${dotsDown / height})`);
}

export function NoteHatch() {
  const hatch = useRef<SVGPatternElement>(null);
  useLayoutEffect(() => {
    if (hatch.current) {
      scaleToPixels(hatch.current);
    }
  });
  return (
    <defs>
      <pattern id={NOTE_HATCH_ID} ref={hatch} patternUnits="userSpaceOnUse" width={SPACING} height={SPACING}>
        <path class="hatch-line" d={LINES} />
      </pattern>
    </defs>
  );
}
