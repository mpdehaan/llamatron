// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
// The canvases that the parts of an instrument are drawn on: each in two layers, one that is drawn again only where a
// setting, the chosen part, its size or the glass's color changed, and over it what moves; what sounds now moved by the
// screen-rate loop (lights.ts), and the points that go along a path by a loop of their own, only while one is shown.
import { PartDrawingKinds, type PartPictureMoment, type UiLightReport } from '../generated/descriptions';
import { type DrawnPart, drawPartMovement, drawPartStill, hasPath, movedCurves, type PartMovement } from './drawPart';
import { placeOf, Sheet, type SheetPlace } from './sheet';

/** The strength of a part that nothing uses. */
const UNUSED_STRENGTH = 0.4;
/** The time between two drawings of a point along a path, in milliseconds. */
const PATH_FRAME = 33;
/** Where a person asks the computer for less movement, no point goes along a path. */
const LESS_MOVEMENT = '(prefers-reduced-motion: reduce)';

/** What a canvas shows: the key of its part, what is drawn of it, and whether nothing uses it. */
export type CanvasPart = { key: string; part: DrawnPart; isUnused: boolean };

/** The reading of a frame: what sounds now, and the output. */
type Reading = Pick<UiLightReport, 'sounding' | 'output'>;

const NOTHING_SOUNDS: Reading = { sounding: null, output: null };

let reading = NOTHING_SOUNDS;
let milliseconds = 0;
let isPathLoopRunning = false;
const canvases = new Set<PartCanvas>();
/** Those to draw from nothing, all together once the work under way is done and before the window is painted. */
const waiting = new Set<PartCanvas>();

export class PartCanvas {
  /** What stays, drawn apart, by the pictures whose own curve what sounds now replaces. */
  private readonly still = new Map<string, HTMLCanvasElement>();
  /** How the canvas was on the page as it was last drawn from nothing. */
  private place: SheetPlace | null = null;
  private lastMovement = '';

  constructor(
    private readonly canvas: HTMLCanvasElement,
    private readonly shown: CanvasPart,
  ) {}

  /** Shown from now on, until the answer is called. */
  show(): () => void {
    canvases.add(this);
    startPathLoop();
    return () => {
      canvases.delete(this);
      waiting.delete(this);
    };
  }

  get hasPath(): boolean {
    return hasPath(this.shown.part);
  }

  private get strength(): number {
    return this.shown.isUnused ? UNUSED_STRENGTH : 1;
  }

  private get moments(): PartPictureMoment[] {
    return reading.sounding?.parts[this.shown.key] ?? [];
  }

  /** Drawn from nothing with the others that are: its settings, its size or the glass's color is another. */
  draw(): void {
    if (waiting.size === 0) {
      queueMicrotask(drawWaiting);
    }
    waiting.add(this);
  }

  /** What was drawn forgotten, and how the canvas is on the page read again. */
  measure(): void {
    this.still.clear();
    this.lastMovement = '';
    this.place = placeOf(this.canvas);
  }

  /** What stays, for the pictures whose own curve is replaced, drawn the first time it is needed. */
  private layer(place: SheetPlace, moved: number[]): HTMLCanvasElement {
    const key = moved.join();
    const drawn = this.still.get(key);
    if (drawn) {
      return drawn;
    }
    const layer = document.createElement('canvas');
    const sheet = Sheet.on(layer, place, this.strength);
    if (sheet) {
      drawPartStill(sheet, this.shown.part, moved);
    }
    this.still.set(key, layer);
    return layer;
  }

  /** Drawn as it is now, where what moves of it is elsewhere than it was: what stays on a layer of its own under what
   * moves, or on the canvas itself while nothing of it moves. */
  move(): void {
    const now = this.movement;
    const movement = JSON.stringify(now);
    if (!this.place || movement === this.lastMovement) {
      return;
    }
    this.lastMovement = movement;
    const { part } = this.shown;
    const sheet = Sheet.on(this.canvas, this.place, this.strength);
    if (!sheet) {
      return;
    }
    if (this.isMoving(now)) {
      sheet.copyFrom(this.layer(this.place, movedCurves(now.moments)));
      drawPartMovement(sheet, part, now);
    } else {
      drawPartStill(sheet, part, []);
    }
  }

  /** What of the reading and of the time gone this part shows. */
  private get movement(): PartMovement {
    const { kind } = this.shown.part.drawing;
    return {
      moments: this.moments,
      routes: kind === PartDrawingKinds.Flows ? (reading.sounding?.routes ?? []) : [],
      output: kind === PartDrawingKinds.Output ? reading.output : null,
      milliseconds: this.hasPath ? milliseconds : 0,
    };
  }

  private isMoving({ moments, routes, output }: PartMovement): boolean {
    return this.hasPath || moments.length > 0 || routes.length > 0 || output !== null;
  }
}

/** Draws those that wait from nothing, each measured before any is drawn on, so that the page is laid out once for all
 * of them and not once for each. */
function drawWaiting(): void {
  const drawn = [...waiting];
  waiting.clear();
  for (const canvas of drawn) {
    canvas.measure();
  }
  for (const canvas of drawn) {
    canvas.move();
  }
}

/** Every canvas drawn from nothing, as in another color of glass. */
export function drawCanvases(): void {
  for (const canvas of canvases) {
    canvas.draw();
  }
}

/** Every canvas moved to what sounds now. */
export function moveCanvases({ sounding, output }: UiLightReport): void {
  reading = { sounding, output };
  for (const canvas of canvases) {
    canvas.move();
  }
}

/** Moves the points along the paths shown, about thirty times a second, until none is shown. */
function movePaths(time: number): void {
  const moving = [...canvases].filter((canvas) => canvas.hasPath);
  isPathLoopRunning = moving.length > 0;
  if (!isPathLoopRunning) {
    return;
  }
  if (time - milliseconds >= PATH_FRAME) {
    milliseconds = time;
    for (const canvas of moving) {
      canvas.move();
    }
  }
  requestAnimationFrame(movePaths);
}

function startPathLoop(): void {
  const isStill = window.matchMedia(LESS_MOVEMENT).matches;
  if (!isStill && !isPathLoopRunning && [...canvases].some((canvas) => canvas.hasPath)) {
    isPathLoopRunning = true;
    requestAnimationFrame(movePaths);
  }
}
