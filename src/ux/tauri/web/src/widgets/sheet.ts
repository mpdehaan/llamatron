// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
// A sheet that the pictures of an instrument's parts are drawn on: a canvas at the screen's own resolution with the pen
// strokes, the shades and the texts every picture is made of, in the ink of the glass it is on. The ink of an LCD is a
// little above its ground, so a strong line has a soft shadow.

/** A half: the middle of a box, a band or a line. */
export const HALF = 0.5;

/** Twice: both sides of what one side is measured of. */
export const TWICE = 2;

/** A place on a sheet, in pixels from its left and its top. */
export type Place = [number, number];

/** A part of a sheet, in pixels. */
export type Area = { x: number; y: number; width: number; height: number };

/** A color's red, green and blue, from 0 to `FULL_CHANNEL`, and its opacity, from 0 to 1. */
export type Channels = { red: number; green: number; blue: number; opacity: number };

/** A color as a canvas mixes it with a strength: its red, green and blue. */
type MixedColor = string;

/** The colors a sheet is drawn in: its ink, its ground, and that of what the cursor is on. */
type SheetColors = { ink: MixedColor; ground: MixedColor; cursor: MixedColor };

/** How a line is drawn: its strength from 0 to 1, its width in pixels, its dashes, and whether it is above the ground. */
export type Stroke = { alpha: number; width: number; dash?: number[]; isRaised?: boolean };

/** How a text is written: its strength, where its place is along it, how large against the sheet's own size, and the
 * least room between it and a text beside it, in pixels. */
type Lettering = { alpha: number; align?: CanvasTextAlign; scale?: number; beside?: number };

/** A text and the place it is written at. */
export type PlacedText = { text: string; at: Place };

/** The strengths of a shade at its top and at its foot, or at a wave's peaks and at its middle. */
type Shade = { from: number; to: number };

/** The stops of a gradient. */
const STOP = { start: 0, middle: 0.5, end: 1 };

/** The most a channel of a color can be. */
export const FULL_CHANNEL = 255;
/** How a browser writes a color that it mixed, each channel as a share of its most. */
const MIXED_COLOR = 'color(';
/** The fewest dots a pixel is drawn with, so that thin lines are smooth on every screen. */
const LEAST_DOTS = 2;
/** The shadow of a raised line. */
const SHADOW = { blur: 2.5, across: 1.2, down: 1.8, alpha: 0.3 };
/** The ground round a text, so that it is read over lines: its width in pixels and its strength. */
const TEXT_GROUND = { width: 3.5, alpha: 0.85 };
/** The room between two texts beside each other, in pixels. */
const TEXT_ROOM = 8;
const HAIR_WIDTH = 0.5;
const BODY_EDGE = 0.9;
const FULL_CIRCLE = TWICE * Math.PI;

/** The channels of a color as a browser gives it. */
export function channelsOf(color: string): Channels {
  const [red = 0, green = 0, blue = 0, opacity = 1] = (color.match(/[\d.]+/g) ?? []).map(Number);
  const scale = color.startsWith(MIXED_COLOR) ? FULL_CHANNEL : 1;
  return { red: red * scale, green: green * scale, blue: blue * scale, opacity };
}

/** A color a browser gives, as a canvas mixes it. */
function mixedColorOf(color: string): MixedColor {
  const { red, green, blue } = channelsOf(color);
  return [red, green, blue].map(Math.round).join(',');
}

/** The colors a canvas's style gives, each by the property that has it. */
function colorsOf({ color, outlineColor, caretColor }: CSSStyleDeclaration): SheetColors {
  return { ink: mixedColorOf(color), ground: mixedColorOf(outlineColor), cursor: mixedColorOf(caretColor) };
}

/** The room a text takes, as those written before it on a sheet left it. */
type TakenRoom = { left: number; right: number; top: number; bottom: number };

/** Whether two texts are apart: one over the other, or beside each other with some room between them. */
const isApart = (one: TakenRoom, other: TakenRoom, beside: number) =>
  one.right + beside <= other.left ||
  other.right + beside <= one.left ||
  one.bottom <= other.top ||
  other.bottom <= one.top;

/** How a canvas is on the page: its width and its height, the colors and the type its style gives, the size of its texts,
 * and the room round the sheet and round each part of it, for what is drawn at its edge; every length in pixels. */
export type SheetPlace = {
  wide: number;
  tall: number;
  colors: SheetColors;
  family: string;
  textSize: number;
  beyond: number;
};

/** How a canvas is on the page now. The browser lays the page out to answer where anything changed since it last did, as
 * a canvas's size does when it is drawn on, so several canvases are measured before any of them is drawn on. */
export function placeOf(canvas: HTMLCanvasElement): SheetPlace {
  const style = getComputedStyle(canvas);
  return {
    wide: canvas.clientWidth,
    tall: canvas.clientHeight,
    colors: colorsOf(style),
    family: style.fontFamily,
    textSize: Number.parseFloat(style.fontSize),
    beyond: -Number.parseFloat(style.marginLeft),
  };
}

/** What every part of one sheet shares: the canvas's pen, its dots a pixel, and how the canvas is on the page. */
type SheetPen = Pick<SheetPlace, 'colors' | 'family' | 'textSize' | 'beyond'> & {
  context: CanvasRenderingContext2D;
  dots: number;
};

export class Sheet {
  private readonly taken: TakenRoom[] = [];

  private constructor(
    private readonly pen: SheetPen,
    readonly width: number,
    readonly height: number,
    /** How strong the sheet's ink is, less than 1 for a part that nothing uses. */
    private readonly strength: number,
  ) {}

  /** A canvas as a clear sheet at the place given, its own or that of the canvas it is copied onto; none where it cannot
   * be drawn on. */
  static on(canvas: HTMLCanvasElement, place: SheetPlace, strength: number): Sheet | null {
    const context = canvas.getContext('2d');
    const { wide, tall, beyond } = place;
    const [width, height] = [wide - TWICE * beyond, tall - TWICE * beyond];
    if (!context || width <= 0 || height <= 0) {
      return null;
    }
    const dots = Math.max(LEAST_DOTS, window.devicePixelRatio);
    const [across, down] = [Math.round(wide * dots), Math.round(tall * dots)];
    if (canvas.width !== across || canvas.height !== down) {
      [canvas.width, canvas.height] = [across, down];
    }
    context.setTransform(dots, 0, 0, dots, beyond * dots, beyond * dots);
    context.clearRect(-beyond, -beyond, wide, tall);
    context.lineJoin = 'round';
    context.lineCap = 'round';
    return new Sheet({ ...place, context, dots }, width, height, strength);
  }

  /** The size of the sheet's texts, in pixels. */
  get textSize(): number {
    return this.pen.textSize;
  }

  /** Draws on a part of the sheet as on a sheet of its own. */
  within({ x, y, width, height }: Area, draw: (part: Sheet) => void): void {
    const { context, beyond } = this.pen;
    context.save();
    context.translate(x, y);
    context.beginPath();
    context.rect(-beyond, -beyond, width + TWICE * beyond, height + TWICE * beyond);
    context.clip();
    draw(new Sheet(this.pen, width, height, this.strength));
    context.restore();
  }

  /** Another canvas of the same size copied onto the sheet. */
  copyFrom(canvas: HTMLCanvasElement): void {
    const { context, beyond } = this.pen;
    context.drawImage(canvas, -beyond, -beyond, this.width + TWICE * beyond, this.height + TWICE * beyond);
  }

  private ink(alpha: number, isUnderCursor = false): string {
    const { ink, cursor } = this.pen.colors;
    return `rgba(${isUnderCursor ? cursor : ink},${alpha * this.strength})`;
  }

  private ground(alpha: number): string {
    return `rgba(${this.pen.colors.ground},${alpha})`;
  }

  /** Draws something with the shadow of what is above the ground. */
  private raised(draw: () => void): void {
    const { context, dots } = this.pen;
    context.save();
    context.shadowColor = this.ink(SHADOW.alpha);
    context.shadowBlur = SHADOW.blur * dots;
    context.shadowOffsetX = SHADOW.across * dots;
    context.shadowOffsetY = SHADOW.down * dots;
    draw();
    context.restore();
  }

  private trace(places: Place[]): void {
    const { context } = this.pen;
    context.beginPath();
    for (const [x, y] of places) {
      context.lineTo(x, y);
    }
  }

  private stroke({ alpha, width, dash = [] }: Stroke): void {
    const { context } = this.pen;
    context.strokeStyle = this.ink(alpha);
    context.lineWidth = width;
    context.setLineDash(dash);
    context.stroke();
    context.setLineDash([]);
  }

  /** A line through places. */
  line(places: Place[], stroke: Stroke): void {
    const draw = () => {
      this.trace(places);
      this.stroke(stroke);
    };
    if (stroke.isRaised) {
      this.raised(draw);
    } else {
      draw();
    }
  }

  /** A thin straight line. */
  hair([fromX, fromY]: Place, [toX, toY]: Place, alpha: number, width = HAIR_WIDTH): void {
    this.line(
      [
        [fromX, fromY],
        [toX, toY],
      ],
      { alpha, width },
    );
  }

  /** The shape round some places filled evenly. */
  fill(places: Place[], alpha: number): void {
    this.trace(places);
    this.pen.context.fillStyle = this.ink(alpha);
    this.pen.context.fill();
  }

  /** The room between a line and the foot under it, shaded lighter toward the foot. */
  shadeUnder(places: Place[], foot: number, { from, to }: Shade): void {
    const [first, last] = [places[0], places.at(-1)];
    if (!first || !last) {
      return;
    }
    const { context } = this.pen;
    const shade = context.createLinearGradient(0, 0, 0, foot);
    shade.addColorStop(STOP.start, this.ink(from));
    shade.addColorStop(STOP.end, this.ink(to));
    this.trace([[first[0], foot], ...places, [last[0], foot]]);
    context.fillStyle = shade;
    context.fill();
  }

  /** The room between a line and the level it swings about, as strong as the shade says at a reach from the level, and
   * at the level. */
  shadeAbout(places: Place[], [level, reach]: [number, number], { from, to }: Shade): void {
    const [first, last] = [places[0], places.at(-1)];
    if (!first || !last) {
      return;
    }
    const { context } = this.pen;
    const shade = context.createLinearGradient(0, level - reach, 0, level + reach);
    shade.addColorStop(STOP.start, this.ink(from));
    shade.addColorStop(STOP.middle, this.ink(to));
    shade.addColorStop(STOP.end, this.ink(from));
    this.trace([[first[0], level], ...places, [last[0], level]]);
    context.fillStyle = shade;
    context.fill();
  }

  /** A closed shape above the ground, strongest at its top and its foot, with a thin edge. */
  body(places: Place[], foot: number, { from, to }: Shade): void {
    const { context } = this.pen;
    const shade = context.createLinearGradient(0, 0, 0, foot);
    shade.addColorStop(STOP.start, this.ink(from));
    shade.addColorStop(STOP.middle, this.ink(to));
    shade.addColorStop(STOP.end, this.ink(from));
    this.raised(() => {
      this.trace(places);
      context.fillStyle = shade;
      context.fill();
      context.strokeStyle = this.ink(1);
      context.lineWidth = BODY_EDGE;
      context.stroke();
    });
  }

  /** A curve of a surface over those behind it: the room under it is the ground's, so that it covers them. */
  cover(places: Place[], [top, foot]: [number, number], { from, to }: Shade): void {
    const { context } = this.pen;
    const shade = context.createLinearGradient(0, top, 0, foot);
    shade.addColorStop(STOP.start, this.ground(from));
    shade.addColorStop(STOP.end, this.ground(to));
    this.trace(places);
    context.fillStyle = shade;
    context.fill();
  }

  /** A band from one edge to another that bends from its left end's height to its right end's, lighter toward its
   * right. */
  band(
    [left, right]: [number, number],
    [from, to]: [number, number],
    thickness: number,
    shade: Shade & { edge: number; isUnderCursor: boolean },
  ): void {
    const { context } = this.pen;
    const [middle, half] = [(left + right) * HALF, thickness * HALF];
    const color = context.createLinearGradient(left, 0, right, 0);
    color.addColorStop(STOP.start, this.ink(shade.from, shade.isUnderCursor));
    color.addColorStop(STOP.end, this.ink(shade.to, shade.isUnderCursor));
    this.raised(() => {
      context.beginPath();
      context.moveTo(left, from - half);
      context.bezierCurveTo(middle, from - half, middle, to - half, right, to - half);
      context.lineTo(right, to + half);
      context.bezierCurveTo(middle, to + half, middle, from + half, left, from + half);
      context.closePath();
      context.fillStyle = color;
      context.fill();
    });
    this.stroke({ alpha: shade.edge, width: HAIR_WIDTH });
  }

  /** A filled box. */
  box({ x, y, width, height }: Area, alpha: number, look: { isRaised?: boolean; isUnderCursor?: boolean } = {}): void {
    const { context } = this.pen;
    const draw = () => {
      context.fillStyle = this.ink(alpha, look.isUnderCursor);
      context.fillRect(x, y, width, height);
    };
    if (look.isRaised) {
      this.raised(draw);
    } else {
      draw();
    }
  }

  private circle([x, y]: Place, radius: number): void {
    this.pen.context.beginPath();
    this.pen.context.arc(x, y, radius, 0, FULL_CIRCLE);
  }

  /** A point above the ground. */
  dot(place: Place, radius: number): void {
    this.raised(() => {
      this.circle(place, radius);
      this.pen.context.fillStyle = this.ink(1);
      this.pen.context.fill();
    });
  }

  /** A ring filled with the ground. */
  ring(place: Place, radius: number, width: number): void {
    this.circle(place, radius);
    this.pen.context.fillStyle = this.ground(1);
    this.pen.context.fill();
    this.stroke({ alpha: 1, width });
  }

  private setType(scale: number): void {
    this.pen.context.font = `700 ${this.textSize * scale}px ${this.pen.family}`;
  }

  /** How wide a text is, in pixels. */
  widthOf(text: string, scale = 1): number {
    this.setType(scale);
    return this.pen.context.measureText(text).width;
  }

  /** A text on the line whose middle is at a place, over whatever is there; left out where it would be over another text
   * of the sheet or past its edge. */
  text(text: string, at: Place, lettering: Lettering): void {
    this.texts([{ text, at }], lettering);
  }

  /** Texts that are read together, each as one text is written; all of them are left out where one would be. */
  texts(texts: PlacedText[], lettering: Lettering): void {
    const written = texts.filter(({ text }) => text !== '');
    const rooms = written.map((text) => this.roomOf(text, lettering));
    const { beside = TEXT_ROOM } = lettering;
    const isFree = (room: TakenRoom, index: number) =>
      [...this.taken, ...rooms.slice(0, index)].every((other) => isApart(room, other, beside));
    if (rooms.every((room, index) => this.isInside(room) && isFree(room, index))) {
      this.taken.push(...rooms);
      for (const text of written) {
        this.write(text, lettering);
      }
    }
  }

  private roomOf({ text, at: [x, y] }: PlacedText, { align = 'left', scale = 1 }: Lettering): TakenRoom {
    const width = this.widthOf(text, scale);
    const starts = { left: x, start: x, center: x - width * HALF, right: x - width, end: x - width };
    const [left, half] = [starts[align], this.textSize * scale * HALF];
    return { left, right: left + width, top: y - half, bottom: y + half };
  }

  private isInside({ left, right }: TakenRoom): boolean {
    return left >= -1 && right <= this.width + 1;
  }

  private write({ text, at: [x, y] }: PlacedText, { alpha, align = 'left', scale = 1 }: Lettering): void {
    const { context } = this.pen;
    this.setType(scale);
    context.textAlign = align;
    context.textBaseline = 'middle';
    context.strokeStyle = this.ground(TEXT_GROUND.alpha);
    context.lineWidth = TEXT_GROUND.width;
    context.strokeText(text, x, y);
    context.fillStyle = this.ink(alpha);
    context.fillText(text, x, y);
  }
}
