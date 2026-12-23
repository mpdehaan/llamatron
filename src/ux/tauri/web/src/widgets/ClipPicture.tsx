// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
// The picture of a pattern a clip shows: its notes or strikes one shape, whatever their number, strikes over a ground
// of their steps that the style sheet draws from the picture's measures.
import { type ClipPicture as Picture, ClipPictureKindValues } from '../generated/descriptions';
import { tokenOf } from './tokens';

/** The class of a clip's picture, and the one of strikes of one sound alone, whose row may be taller. */
export const CLIP_PICTURE = 'clip-picture';
const LONE = 'lone';

/** The style sheet's tokens of the parts a picture is counted in across and down, written from the Rust. */
const PICTURE_ACROSS_TOKEN = '--picture-across';
const PICTURE_DOWN_TOKEN = '--picture-down';

/** The shape of each picture drawn, made once however many clips show it. */
const shapes = new WeakMap<Picture, string>();

function shapeOf(picture: Picture): string {
  const known = shapes.get(picture);
  if (known !== undefined) {
    return known;
  }
  const shape = picture.boxes
    .map(([left, top, width, height]) => `M${left} ${top}h${width}v${height}h${-width}z`)
    .join('');
  shapes.set(picture, shape);
  return shape;
}

export function ClipPicture({ picture }: { picture: Picture }) {
  const across = tokenOf(PICTURE_ACROSS_TOKEN);
  const isLone = picture.kind === ClipPictureKindValues.Strikes && picture.rows === 1;
  const measures = {
    '--picture-rows': picture.rows,
    '--picture-steps': picture.steps,
    '--picture-beat': `calc(100% * ${picture.beat} / ${across})`,
  };
  return (
    <svg
      class={[CLIP_PICTURE, picture.kind, isLone && LONE].filter(Boolean).join(' ')}
      style={measures}
      viewBox={`0 0 ${across} ${tokenOf(PICTURE_DOWN_TOKEN)}`}
      preserveAspectRatio="none"
      aria-hidden="true"
    >
      <path d={shapeOf(picture)} />
    </svg>
  );
}
