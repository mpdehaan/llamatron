// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
// The output of an instrument or a mixer drawn on a sheet: over the marks of the frequencies the level of each band as a
// bar with a mark at the highest it reached, while it sounds; after it a pale outline of what it last played, and nothing
// before it has played; and under them where an instrument is between the speakers.
import type { OutputPicture, SpeakersPicture, UiOutputReading } from '../generated/descriptions';
import { HALF, TWICE, type Place, type Sheet } from './sheet';

/** The output to draw, large or on its tile, and the parts the drawing's width and height are counted in. */
export type DrawnOutput = { output: OutputPicture; isLarge: boolean; side: number };

/** The room under the bars in the sheet's type sizes: the speakers' line, and over it the texts of the marks where the
 * drawing is large. */
const SPEAKERS_ROOM = 1.7;
const MARKS_ROOM = 1.3;
const SPEAKERS = { alpha: 0.8, line: 0.5, width: 1, beside: 1.2, point: 5 };
const MARK = { line: 0.13, text: 0.62 };
const FOOT_LINE = { alpha: 0.5, width: 0.8 };
const BARS = { alpha: 0.85, gap: 1 };
const PEAK = { alpha: 1, height: 2 };
const OUTLINE = { alpha: 0.4, width: 1.3 };
const footOf = (sheet: Sheet, { output, isLarge }: DrawnOutput) =>
  sheet.height - sheet.textSize * ((output.between_speakers ? SPEAKERS_ROOM : 0) + (isLarge ? MARKS_ROOM : 0));

export function drawOutput(sheet: Sheet, drawn: DrawnOutput): void {
  const { output, isLarge, side } = drawn;
  const foot = footOf(sheet, drawn);
  const end = sheet.textSize * HALF;
  for (const { across, text } of output.marks) {
    const x = (across / side) * sheet.width;
    sheet.hair([x, 0], [x, foot], MARK.line);
    if (isLarge) {
      sheet.text(text, [x, foot + end * MARKS_ROOM], { alpha: MARK.text, align: 'center' });
    }
  }
  sheet.hair([0, foot], [sheet.width, foot], FOOT_LINE.alpha, FOOT_LINE.width);
  if (output.between_speakers) {
    drawSpeakers(sheet, output.between_speakers, side);
  }
}

function drawSpeakers(sheet: Sheet, { pan, left, right }: SpeakersPicture, side: number): void {
  const line = sheet.height - sheet.textSize * HALF;
  sheet.text(left, [0, line], { alpha: SPEAKERS.alpha });
  sheet.text(right, [sheet.width, line], { alpha: SPEAKERS.alpha, align: 'right' });
  const [from, to] = [sheet.textSize * SPEAKERS.beside, sheet.width - sheet.textSize * SPEAKERS.beside];
  sheet.hair([from, line], [to, line], SPEAKERS.line, SPEAKERS.width);
  sheet.dot([from + (pan / side) * (to - from), line], SPEAKERS.point);
}

export function drawOutputLevels(sheet: Sheet, drawn: DrawnOutput, reading: UiOutputReading): void {
  const { side } = drawn;
  const foot = footOf(sheet, drawn);
  const { levels, peaks, is_sounding: isSounding } = reading;
  const band = sheet.width / levels.length;
  const down = (place: number) => (place / side) * foot;
  if (!isSounding) {
    const tops = peaks.map((top, at): Place => [(at + HALF) * band, down(top)]);
    sheet.line([[0, foot], ...tops, [sheet.width, foot]], OUTLINE);
    return;
  }
  const width = band - TWICE * BARS.gap;
  const shown = (top: number) => top < side;
  levels.forEach((top, at) => {
    if (shown(top)) {
      const bar = { x: at * band + BARS.gap, y: down(top), width, height: foot - down(top) };
      sheet.box(bar, BARS.alpha);
    }
  });
  peaks.forEach((top, at) => {
    if (shown(top)) {
      sheet.box({ x: at * band + BARS.gap, y: down(top), width, height: PEAK.height }, PEAK.alpha);
    }
  });
}
