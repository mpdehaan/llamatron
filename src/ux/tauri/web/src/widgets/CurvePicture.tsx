// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
// A picture of a part of an instrument: the marks along its foot, the line for nothing and its curves, the last over the
// others, stretched to the room it has, but a path over a plane, which has neither and is drawn as wide as it is high;
// and large, under its name and over what its marks say.
import {
  type PartCurve,
  type PartCurveRole,
  PartCurveRoleValues,
  type PartCurveShape,
  PartCurveShapeValues,
  type PartPicture,
} from '../generated/descriptions';
import { HALF, pictureSide } from './pictureSide';

/** The class of a part's picture. */
export const CURVE_PICTURE = 'curve-picture';

/** The paths of a curve: the room it fills, where it fills any, and its line. */
type Paths = { room: string | null; line: string };

/** The paths of each curve drawn, made once however often it is drawn. */
const paths = new WeakMap<PartCurve, Paths>();

/** The points joined by a line. */
function joined(points: PartCurve['points']): string {
  return points.map(([across, down], at) => `${at === 0 ? 'M' : 'L'}${across} ${down}`).join('');
}

/** The room between the points and a line across at a height. */
function filledTo(points: PartCurve['points'], height: number): string | null {
  const [first, last] = [points[0], points.at(-1)];
  return first && last ? `${joined(points)}L${last[0]} ${height}L${first[0]} ${height}Z` : null;
}

/** How far across a ring is, in the picture's parts. */
const RING_SIZE = 120;

/** A ring at each point. */
function rings(points: PartCurve['points']): string {
  const reach = RING_SIZE * HALF;
  const arc = `a${reach} ${reach} 0 0 1`;
  const ring = ([across, down]: [number, number]) =>
    `M${across - reach} ${down}${arc} ${RING_SIZE} 0${arc} ${-RING_SIZE} 0`;
  return points.map(ring).join('');
}

/** A bar at each point, from the line for nothing. */
function bars(points: PartCurve['points'], base: number): string {
  return points.map(([across, down]) => `M${across} ${base}V${down}`).join('');
}

function pathsOf(curve: PartCurve, base: number, side: number): Paths {
  const { points, shape } = curve;
  switch (shape) {
    case PartCurveShapeValues.Line:
      return { room: null, line: joined(points) };
    case PartCurveShapeValues.FilledToFoot:
      return { room: filledTo(points, side), line: joined(points) };
    case PartCurveShapeValues.FilledToBase:
      return { room: filledTo(points, base), line: joined(points) };
    case PartCurveShapeValues.Bars:
    case PartCurveShapeValues.Marks:
      return { room: null, line: bars(points, base) };
    case PartCurveShapeValues.Rings:
      return { room: null, line: rings(points) };
  }
}

function knownPaths(curve: PartCurve, base: number, side: number): Paths {
  const known = paths.get(curve) ?? pathsOf(curve, base, side);
  paths.set(curve, known);
  return known;
}

/** Whether a curve's points are each a bar of its own. */
const hasBars = (shape: PartCurveShape) => shape === PartCurveShapeValues.Bars || shape === PartCurveShapeValues.Marks;

/** The class of what a curve shows. */
const ROLE_CLASSES: Readonly<Record<PartCurveRole, string>> = {
  [PartCurveRoleValues.Own]: 'own',
  [PartCurveRoleValues.Compared]: 'compared',
  [PartCurveRoleValues.Past]: 'past',
};

function Curve({ curve, base, side }: { curve: PartCurve; base: number; side: number }) {
  const { room, line } = knownPaths(curve, base, side);
  const role = ROLE_CLASSES[curve.role];
  const ends = curve.points.map(([across, down]) => `M${across} ${down}h0`).join('');
  return (
    <>
      {room !== null && <path class="curve-room" d={room} />}
      <path class={hasBars(curve.shape) ? `curve ${role} bars` : `curve ${role}`} d={line} />
      {curve.shape === PartCurveShapeValues.Marks && <path class={`curve ${role} ends`} d={ends} />}
    </>
  );
}

/** The level of a picture drawn as high as it is, in percent. */
const FULL_PERCENT = 100;

/** A part's picture, its curves drawn from the line for nothing as high as its level, in percent of its loudest. */
export function CurvePicture({ picture, level = FULL_PERCENT }: { picture: PartPicture; level?: number }) {
  const side = pictureSide();
  const { base, marks, curves, is_path: isPath } = picture;
  const height = level / FULL_PERCENT;
  const fit = isPath ? 'xMidYMid meet' : 'none';
  return (
    <svg class={CURVE_PICTURE} viewBox={`0 0 ${side} ${side}`} preserveAspectRatio={fit} aria-hidden="true">
      <path class="curve-marks" d={marks.map(({ across }) => `M${across} 0V${side}`).join('')} />
      {!isPath && <path class="curve-base" d={`M0 ${base}H${side}`} />}
      <g transform={`translate(0 ${base * (1 - height)}) scale(1 ${height})`}>
        {curves.map((curve) => (
          <Curve curve={curve} base={base} side={side} />
        ))}
      </g>
    </svg>
  );
}

/** A picture of a part large beside its settings, under its name and over what its marks say. */
export function LargePicture({ picture }: { picture: PartPicture }) {
  const side = pictureSide();
  return (
    <div class="large-picture">
      <div class="picture-name">{picture.heading}</div>
      <CurvePicture picture={picture} />
      <div class="picture-marks">
        {picture.marks.map(({ across, text }) => (
          <span style={{ '--mark-place': across / side }}>{text}</span>
        ))}
      </div>
    </div>
  );
}
