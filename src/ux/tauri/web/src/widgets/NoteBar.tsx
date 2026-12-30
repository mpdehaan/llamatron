// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
// A note in a drawing's layer of shapes: its bar, as dark as its description says, solid or of dots, with the slanted
// cuts of a repeated note; and the signs in circles at its corners. Its lengths are in the layer's dots; the signs are
// in a layer of their own, measured in the glass's pixels, so that they are round.
import { ICON_DRAWINGS } from '../icons';
import type { BarCuts, CornerSign, DotArea, Primitive } from '../generated/descriptions';
import { CornerSignValues, IconValues, RoleValues } from '../generated/descriptions';
import { NOTE_DOTS } from './NoteFills';
import { HALF } from './sheet';

/** The style sheet's token of how dark a bar is. */
const DARKNESS_TOKEN = '--bar-darkness';
/** How far a cut's ends are from its middle across, and from the bar's top and foot. */
const CUT_LEAN = 1.25;
const CUT_MARGIN = 0.75;

/** A whole, in percent. */
const PERCENT = 100;

type BarShown = Extract<Primitive, { kind: 'Bar' }>;
export type CornerShown = Extract<Primitive, { kind: 'Corner' }>;

/** The cuts of a bar, evenly along the width that they divide, each leaning to the right. */
function Cuts({ area, cuts, isOnInk }: { area: DotArea; cuts: BarCuts; isOnInk: boolean }) {
  const { left, top, height } = area;
  const { count, width } = cuts;
  const middles = Array.from({ length: count }, (_, at) => left + (width * (at + 1)) / (count + 1));
  const kind = `bar-cut${isOnInk ? ' on-ink' : ''}${cuts.is_dashed ? ' is-dashed' : ''}`;
  return (
    <>
      {middles.map((middle) => (
        <line
          class={kind}
          x1={middle - CUT_LEAN}
          y1={top + height - CUT_MARGIN}
          x2={middle + CUT_LEAN}
          y2={top + CUT_MARGIN}
        />
      ))}
    </>
  );
}

/** A note's bar; one of dots is solid under the glass around its dots, inside its outline. */
export function NoteBar({ bar, kind }: { bar: BarShown; kind: string }) {
  const { area, look, role } = bar;
  const box = { x: area.left, y: area.top, width: area.width, height: area.height };
  const darkness = { [DARKNESS_TOKEN]: `${look.darkness}%` };
  const isDotted = look.is_dotted && role === RoleValues.Note;
  const isOnInk = role === RoleValues.Note && !isDotted;
  return (
    <>
      <rect class={`note-bar ${kind}`} style={darkness} {...box} />
      {isDotted && (
        <>
          <rect style={{ fill: NOTE_DOTS }} {...box} />
          <rect class="bar-outline" style={darkness} {...box} />
        </>
      )}
      <Cuts area={area} cuts={look.cuts} isOnInk={isOnInk} />
    </>
  );
}

/** The square a corner's sign is drawn on, and its circle's radius in it. */
const SIGN_SIDE = 16;
const SIGN_RADIUS = 7.2;
/** The mark of an accent and the letter of a keyswitch, as lines on the square. */
const ACCENT_LINES = 'M5.6 4.9L11 8L5.6 11.1';
const KEYSWITCH_LINES = 'M6.2 3.8V12M10.4 6.4L6.2 9.8M7.9 8.6L10.7 12';
/** The dice's side on the square. */
const DICE_SIDE = 10;

/** The dice of a Draw, as on its button, in the middle of the square. */
function Dice() {
  const [width, height, , , outline] = ICON_DRAWINGS[IconValues.Dice].icon;
  const corner = (SIGN_SIDE - DICE_SIDE) * HALF;
  return (
    <svg x={corner} y={corner} width={DICE_SIDE} height={DICE_SIDE} viewBox={`0 0 ${width} ${height}`}>
      <path class="sign-shape" d={[outline].flat().join('')} />
    </svg>
  );
}

function Sign({ sign }: { sign: CornerSign }) {
  switch (sign) {
    case CornerSignValues.Accent:
      return <path class="sign-lines" d={ACCENT_LINES} />;
    case CornerSignValues.Keyswitch:
      return <path class="sign-lines" d={KEYSWITCH_LINES} />;
    case CornerSignValues.Draw:
      return <Dice />;
  }
}

/** The signs of a drawing, its size in dots, and the columns and lines the style sheet gives its layers their size by. */
type SignsShown = {
  corners: CornerShown[];
  size: { across: number; down: number };
  place: Record<string, number>;
  /** The class of a sign's circle. */
  kind: string;
};

/** A share of a whole as the style sheet writes it. */
const percentOf = (part: number, whole: number) => `${(PERCENT * part) / whole}%`;

/** The signs at the corners of a drawing's notes, over its layer of shapes, whose size in dots is given: each in a
 * circle in the middle of its area, as large as fits it, which the glass's pixels make round. */
export function CornerSigns({ corners, size, place, kind }: SignsShown) {
  const middle = SIGN_SIDE * HALF;
  return (
    <svg class="drawing-signs" style={place} aria-hidden="true">
      {corners.map(({ area, sign }) => (
        <svg
          x={percentOf(area.left, size.across)}
          y={percentOf(area.top, size.down)}
          width={percentOf(area.width, size.across)}
          height={percentOf(area.height, size.down)}
          viewBox={`0 0 ${SIGN_SIDE} ${SIGN_SIDE}`}
        >
          <circle class={kind} cx={middle} cy={middle} r={SIGN_RADIUS} />
          <Sign sign={sign} />
        </svg>
      ))}
    </svg>
  );
}
