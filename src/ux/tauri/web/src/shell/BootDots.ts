// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
// The main glass's own dots, as a monochrome liquid-crystal screen has them, drawn while the box turns on: a grid of
// square dots over the whole glass, faintly seen unlit; the title screen (art/title.txt, the program's icon widened to
// the glass by llamatron-helper generate-boot-art) lit in sixteen shades of the glass's green, two dots to each of its
// pixels, as tall as the glass and cut to its width at the middle, its darkest shade between its dots; and the
// tracker's splash in the open sky above the
// llama, a pixel to each cell of its letters and its scanner, each lit toward the lightest shade as brightly as the
// title card lights it. Each lit dot casts its faint shadow on the backlight behind it. The dots are counted in the
// screen's own device pixels, so their edges stay sharp.
import titleArt from '../../art/title.txt?raw';
import type { UiSplashFrames } from '../generated/descriptions';
import { characters } from '../widgets/characters';

/** How far each part of the dots is lit, 0 to 1: the unlit grid, the title screen, and the splash. */
export type DotsLook = { grid: number; scene: number; splash: number };

const HEX = 16;
const LIGHTEST = 15;
/** The title screen's rows of shades, each 0 the darkest to `LIGHTEST`. */
const SCENE = titleArt
  .trim()
  .split('\n')
  .map((row) => characters(row).map((digit) => parseInt(digit, HEX)));
/** Dots to each of the title screen's pixels, across and down. */
const DOTS_A_PIXEL = 2;
/** The title screen's row the splash's top row stands on, in the open sky above the llama. */
const SPLASH_TOP = 2;
/** The share of a dot's pitch left between it and the next, the fewest device pixels that is, and how far a lit
 * dot's shadow falls, as a share of the pitch. */
const GAP_SHARE = 0.14;
const SHADOW_FALL = 0.12;
/** The fewest device pixels from one dot to the next: a dot and its gap. */
const LEAST_PITCH = 2;
/** The sides a centered thing's spare room is shared between. */
const SIDES = 2;

let drawn = '';

/** The dots' colors from the style sheet: unlit, the darkest and lightest of the title screen's shades, and a dot's
 * shadow. */
function colors(canvas: HTMLElement): { unlit: string; darkest: number[]; lightest: number[]; shadow: string } {
  const style = getComputedStyle(canvas);
  const read = (name: string) => style.getPropertyValue(name).trim();
  const channels = (hex: string) => (hex.match(/[\da-f]{2}/gi) ?? []).map((pair) => parseInt(pair, HEX));
  return {
    unlit: read('--dot-unlit'),
    darkest: channels(read('--dot-dark')),
    lightest: channels(read('--dot-lightest')),
    shadow: read('--dot-shadow'),
  };
}

/** Each of the sixteen shades, the darkest first, as a color between the darkest and the lightest. */
function shades(darkest: number[], lightest: number[]): string[] {
  return Array.from({ length: LIGHTEST + 1 }, (_, shade) => {
    const mix = darkest.map((channel, at) => Math.round(channel + ((lightest[at] - channel) * shade) / LIGHTEST));
    return `rgb(${mix.join(' ')})`;
  });
}

/** Where a thing starts, centered in a room: its spare room shared between its two sides, the start on a whole unit. */
function centeredStart(room: number, used: number): number {
  return Math.floor((room - used) / SIDES);
}

/** The main glass's dots drawn on its canvas as the look says, the splash's frame over the title screen; nothing is
 * drawn again while nothing has changed. */
export function paintDots(canvas: HTMLCanvasElement, look: DotsLook, frame: number[][] | null, splash: UiSplashFrames) {
  const ratio = window.devicePixelRatio || 1;
  const box = canvas.getBoundingClientRect();
  const [width, height] = [Math.round(box.width * ratio), Math.round(box.height * ratio)];
  const key = [width, height, look.grid, look.scene, look.splash, frame ? JSON.stringify(frame) : ''].join();
  if (key === drawn && canvas.width === width) {
    return;
  }
  drawn = key;
  canvas.width = width;
  canvas.height = height;
  const context = canvas.getContext('2d');
  if (!context) {
    return;
  }
  const [sceneWidth, sceneHeight] = [SCENE[0]?.length ?? 0, SCENE.length];
  const pitch = Math.max(LEAST_PITCH, Math.floor(height / (sceneHeight * DOTS_A_PIXEL)));
  const [count, rows] = [Math.floor(width / pitch), Math.floor(height / pitch)];
  const left = centeredStart(width, count * pitch);
  const top = centeredStart(height, rows * pitch);
  const size = pitch - Math.max(1, Math.round(pitch * GAP_SHARE));
  const fall = Math.max(1, Math.round(pitch * SHADOW_FALL));
  // The title screen's pixel under each dot, the screen cut to the glass's width at its middle.
  const firstPixel = centeredStart(sceneWidth, count / DOTS_A_PIXEL);
  const firstSplash = centeredStart(sceneWidth, splash.columns);
  const shade = new Uint8Array(count * rows);
  for (let row = 0; row < rows; row++) {
    const y = Math.min(sceneHeight - 1, Math.floor(row / DOTS_A_PIXEL));
    for (let column = 0; column < count; column++) {
      const x = Math.min(sceneWidth - 1, Math.max(0, firstPixel + Math.floor(column / DOTS_A_PIXEL)));
      let value = SCENE[y][x];
      const cell = frame?.[y - SPLASH_TOP]?.[x - firstSplash] ?? 0;
      if (cell) {
        value += (LIGHTEST - value) * (cell / splash.levels) * look.splash;
      }
      shade[row * count + column] = Math.round(value);
    }
  }

  const { unlit, darkest, lightest, shadow } = colors(canvas);
  const palette = shades(darkest, lightest);
  const dot = (index: number, offset: number) => {
    context.fillRect(
      left + (index % count) * pitch + offset,
      top + Math.floor(index / count) * pitch + offset,
      size,
      size,
    );
  };
  context.globalAlpha = look.grid;
  context.fillStyle = unlit;
  for (let index = 0; index < count * rows; index++) {
    dot(index, 0);
  }
  if (look.scene <= 0) {
    return;
  }
  const byShade: number[][] = palette.map(() => []);
  shade.forEach((value, index) => byShade[value].push(index));
  // The title screen lights as a picture of its own: its darkest shade fills the gaps between its dots, the glass's
  // backlight no longer showing through them.
  context.globalAlpha = look.scene;
  context.fillStyle = palette[0];
  context.fillRect(0, 0, width, height);
  context.fillStyle = shadow;
  for (let index = 0; index < shade.length; index++) {
    dot(index, fall);
  }
  byShade.forEach((indexes, value) => {
    context.fillStyle = palette[value];
    for (const index of indexes) {
      dot(index, 0);
    }
  });
}
