// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
// What the drawing of a scene has beside the lines and boxes of every drawing: the notes of its tracks, those that many
// tracks play filled with lines at 45 degrees, and the names beside them, a track's in the color of its notes.
import type { DotArea, PictureBox, Primitive, TrackColor } from '../generated/descriptions';
import { NameSideValues, PrimitiveKinds } from '../generated/descriptions';
import { MANY_HATCH } from './NoteFills';
import { tokenOf } from './tokens';

/** The class of a name at a place of a drawing, and the one of a name whose right end is at its place. */
export const DRAWN_NAME = 'drawn-name';
export const ENDS_THERE = 'ends-there';
/** The tokens of the dots from a drawing's left and top that a name is at. */
export const DOTS_FROM_LEFT = '--dots-from-left';
export const DOTS_FROM_TOP = '--dots-from-top';

/** The style sheet's token of the parts of a dot that the notes are placed in, written from the Rust. */
const PARTS_OF_A_DOT_TOKEN = '--parts-of-a-dot';
/** The token that the style sheet draws a track's notes and its name in. */
const TRACK_INK_TOKEN = '--track-ink';

/** The notes of a track of a scene, or those that many of its tracks play. */
export type TrackNotesShown = Extract<Primitive, { kind: 'TrackNotes' | 'ManyTracks' }>;
export type NameShown = Extract<Primitive, { kind: 'Name' }>;

/** The style of what is drawn in a track's color, which the style sheet has by the track's sound and its number. */
const inkOf = ({ sound, number }: TrackColor) => ({
  [TRACK_INK_TOKEN]: `var(--${sound.toLowerCase()}-track-${number})`,
});

/** Boxes counted in parts of a dot from an area's left and top as one shape in dots. */
function shapeInDots({ left, top }: DotArea, boxes: PictureBox[]): string {
  const parts = tokenOf(PARTS_OF_A_DOT_TOKEN);
  const box = ([x, y, width, height]: PictureBox) =>
    `M${left + x / parts} ${top + y / parts}h${width / parts}v${height / parts}h${-width / parts}z`;
  return boxes.map(box).join('');
}

export function TrackNotes({ notes, kind }: { notes: TrackNotesShown; kind: string }) {
  const shape = shapeInDots(notes.area, notes.boxes);
  if (notes.kind === PrimitiveKinds.TrackNotes) {
    return <path class={kind} style={inkOf(notes.color)} d={shape} />;
  }
  return (
    <>
      <path class={kind} d={shape} />
      <path style={{ fill: MANY_HATCH }} d={shape} />
    </>
  );
}

export function DrawnName({ name, kind }: { name: NameShown; kind: string }) {
  const place = { [DOTS_FROM_LEFT]: name.at.x, [DOTS_FROM_TOP]: name.at.y };
  const side = name.side === NameSideValues.Left ? ` ${ENDS_THERE}` : '';
  return (
    <span class={`${DRAWN_NAME}${side} ${kind}`} style={{ ...place, ...(name.color && inkOf(name.color)) }}>
      {name.text}
    </span>
  );
}
