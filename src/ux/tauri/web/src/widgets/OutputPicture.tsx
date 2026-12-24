// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
// An instrument's output: the level of each band of frequencies as a bar with a mark at the highest it reached, over the
// marks of the frequencies and the line that shows where the instrument is between the speakers. The bars are moved by
// the screen-rate loop (lights.ts), outside the toolkit for speed: while the instrument sounds the bars and their marks,
// after it a pale outline of what it last played, and nothing before it has played.
import type { OutputPicture as Shown, UiOutputReading } from '../generated/descriptions';
import { HALF, pictureSide } from './pictureSide';

/** The class of the drawing whose bars the loop moves, and the classes of its three paths. */
export const OUTPUT_BARS = 'output-bars';
const LEVELS = 'output-levels';
const PEAKS = 'output-peaks';
const OUTLINE = 'output-outline';

/** The share of a band's width that its bar takes. */
const BAR_SHARE = 0.62;

export function OutputPicture({ output }: { output: Shown }) {
  const side = pictureSide();
  return (
    <div class="output-picture">
      <svg class={OUTPUT_BARS} viewBox={`0 0 ${side} ${side}`} preserveAspectRatio="none" aria-hidden="true">
        <path class="curve-base" d={`M0 ${side}H${side}`} />
        <path class={OUTLINE} />
        <path class={LEVELS} />
        <path class={PEAKS} />
      </svg>
      <div class="picture-marks">
        {output.marks.map(({ across, text }) => (
          <span style={{ '--mark-place': across / side }}>{text}</span>
        ))}
      </div>
      <div class="output-pan">
        <span>{output.left}</span>
        <span class="pan-line" style={{ '--pan-place': output.pan / side }} />
        <span>{output.right}</span>
      </div>
    </div>
  );
}

/** What each path of the drawing draws for a reading. */
function pathsOf(reading: UiOutputReading | null, side: number): Record<string, string> {
  if (!reading) {
    return { [LEVELS]: '', [PEAKS]: '', [OUTLINE]: '' };
  }
  const { levels, peaks, is_sounding: isSounding } = reading;
  const band = side / levels.length;
  const width = band * BAR_SHARE;
  const left = (at: number) => at * band + (band - width) * HALF;
  const isOverNothing = (top: number) => top < side;
  if (!isSounding) {
    const tops = peaks.map((top, at) => `L${(at + HALF) * band} ${top}`).join('');
    return { [LEVELS]: '', [PEAKS]: '', [OUTLINE]: `M0 ${side}${tops}L${side} ${side}` };
  }
  const bars = levels.map((top, at) => (isOverNothing(top) ? `M${left(at)} ${side}V${top}h${width}V${side}Z` : ''));
  const marks = peaks.map((top, at) => (isOverNothing(top) ? `M${left(at)} ${top}h${width}` : ''));
  return { [LEVELS]: bars.join(''), [PEAKS]: marks.join(''), [OUTLINE]: '' };
}

/** Moves a drawing's bars to a reading, or to nothing; a path that stays as it is, left alone. */
export function moveOutputBars(drawing: Element, reading: UiOutputReading | null): void {
  for (const [name, path] of Object.entries(pathsOf(reading, pictureSide()))) {
    const element = drawing.querySelector(`.${name}`);
    if (element && (element.getAttribute('d') ?? '') !== path) {
      element.setAttribute('d', path);
    }
  }
}
