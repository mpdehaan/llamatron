// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
// The box that shows a pattern: its play button at the left, its name and what is beside the name, the picture of its
// notes under them, and what moves over the picture as it plays.
import type { ComponentChildren } from 'preact';
import {
  type ClipPicture as Picture,
  type UiLightId,
  UiLightStateValues,
  type UiTargetId,
} from '../generated/descriptions';
import { ClipPicture } from './ClipPicture';

/** A name in a box: cut with "…" where it is too long, the whole name shown under the pointer; with a target of its own
 * where a press on it is not one on the box. */
export function Name({ text, target }: { text: string; target?: UiTargetId }) {
  return (
    <span class="name" title={text} data-target={target}>
      {text}
    </span>
  );
}

/** A button that plays, its sign drawn by the state of the box it is in; what it does under the pointer. */
export function PlayButton({ target, hint }: { target: UiTargetId; hint: string | null }) {
  return (
    <span class="play-button" data-target={target} title={hint ?? undefined}>
      <span class="play-sign" />
    </span>
  );
}

type UiClipTile = {
  classes: string;
  target: UiTargetId;
  light: UiLightId | null;
  play: UiTargetId;
  hint: string | null;
  picture: Picture | undefined;
  /** The name and what is beside it. */
  line: ComponentChildren;
  /** What moves over the picture. */
  children: ComponentChildren;
};

/** The state is the light's to write, so that a tile that has lost its light gets the state back of one that is stopped. */
export function ClipTile({ classes, target, light, play, hint, picture, line, children }: UiClipTile) {
  return (
    <div
      class={`${classes} playable`}
      data-target={target}
      data-light={light ?? undefined}
      data-state={light === null ? UiLightStateValues.Stopped : undefined}
    >
      <PlayButton target={play} hint={hint} />
      <span class="line">{line}</span>
      {picture && <ClipPicture picture={picture} />}
      {children}
    </div>
  );
}
