// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
// The box turning on and off, as hardware does. Every glass cell of the window, unlit, is clear glass over the circuit
// board under it (drawn by llamatron-helper generate-boot-art: art/board.jpg, its picture of all that never changes,
// costly to draw, and over it art/board_live.svg, the lights, the red display and the printed words), seen deeper
// down and softened: a layer
// over the window, clipped to the cells' panes, so that the frame between them stays solid. As the box turns on, it is
// dark; the power light lights and the red display lights every segment; the board shows through every pane while
// the status lights blink a self-test and the display counts up; the backlight rises like phosphor and the main
// glass's dots light the title screen, the icon's llama in its scene (BootDots.ts), the tracker's splash's letters
// standing still in the open sky above the llama as they fade in with it, then its scanner sweeping once under them;
// the glow settles and the window shows through. As the power button turns it off, some lights
// flicker, the lights go out one by one as the backlight fades, and the board stays under the glass as the program
// quits, nothing turning the box on again. Any key or click skips the boot or the shutdown to its end; with the
// system's reduced motion, neither plays. Each stage's time is Rust's (UiBootTimes, UiShutdownTimes); the clock that runs them can be
// stopped at a time for the test door's pictures. Whatever becomes of its drawing, the boot ends in the window a
// moment after its time is up.
import boardPicture from '../../art/board.jpg';
import liveArt from '../../art/board_live.svg?raw';
import { render, type ComponentChild } from 'preact';
import { perform } from '../bridge';
import type { UiBootDescription } from '../generated/descriptions';
import { characters } from '../widgets/characters';
import { paintDots } from './BootDots';

/** What the box is doing: turning on, turning off, or off; nothing while it is on. The page's `data-power` holds it,
 * which the styles read. */
const MODE = { Boot: 'boot', Shutdown: 'shutdown', Off: 'off' } as const;
type Mode = (typeof MODE)[keyof typeof MODE];
/** The stages of the boot and of the shutdown, which the layer's `data-stage` holds for the styles and the door. */
const STAGE = {
  Dark: 'dark',
  Power: 'power',
  SelfTest: 'self-test',
  Phosphor: 'phosphor',
  Splash: 'splash',
  Settle: 'settle',
  Flicker: 'flicker',
  Dying: 'dying',
  Glow: 'glow',
  Off: 'off',
} as const;
type Stage = (typeof STAGE)[keyof typeof STAGE];

/** The page's element the boot's layer is drawn in. */
const ROOT_ID = 'boot';
/** The glass cells the board shows through: the main glass, where the dots light, and the others. */
const MAIN_PANE = '.glass-stack';
const OTHER_PANES = '.sidebar-list, .filter, .clock, .info-lcd, .sidebar-heading, .page-caption';
const REDUCED_MOTION = '(prefers-reduced-motion: reduce)';
/** Each digit's lit segments, as a seven-segment display lights them: a top, b top right, c bottom right, d bottom,
 * e bottom left, f top left, g middle; and every segment with the point, as the display tests itself. */
const DIGIT_SEGMENTS = ['abcdef', 'bc', 'abdeg', 'abcdg', 'bcfg', 'acdfg', 'acdefg', 'abc', 'abcdefg', 'abcdfg'];
const EVERY_SEGMENT = 'abcdefgp';
const DECIMAL = 10;
/** How long past the boot's own length it may run before the window is shown whatever it is doing, in ms. */
const FAILSAFE_GRACE = 1000;
/** How far the board tilts across the window, from -1 to 1. */
const TILT_RANGE = 2;

let description: UiBootDescription | null = null;
let mode: Mode | null = null;
let startedAt = 0;
let frozenAt: number | null = null;
let shownCount = '';
let drawnAt: number | null = null;
let endedAt: number | null = null;
/** A power request the boot sent itself, as a click or a key woke the box; the test door waits for its answer. */
let pending: Promise<unknown> = Promise.resolve();
let tilt = { x: 0, y: 0 };
let failsafe: ReturnType<typeof setTimeout> | undefined;
/** When the last frame was drawn, the longest wait between two frames since the box last began to turn on or off,
 * and how far into what it plays that wait ended, in the page's milliseconds. */
let frameAt: number | null = null;
let longestFrame = 0;
let longestFrameAt = 0;

/** The lights the board has: the power light, then the status lights. */
const lightCount = (liveArt.match(/class="light /g) ?? []).length;

/** How long the boot plays, every stage to the end of its settling into the window, in ms. */
function bootLength({ times }: UiBootDescription): number {
  return times.dark + times.power + times.self_test + times.splash_delay + times.splash + times.settle;
}

/** The share of a stretch of time passed by a time, from 0 before it to 1 after it. */
function share(time: number, start: number, length: number): number {
  return Math.min(1, Math.max(0, (time - start) / Math.max(length, 1)));
}

/** The look at a time into the boot: how lit the board is, how far the backlight has risen, how
 * many lights are lit, which of the boot's stages it is, how lit the title screen's and the splash's dots are, which splash
 * frame shows, what the red display shows, and how much of the window the layer still covers. */
function bootLook(time: number, boot: UiBootDescription) {
  const { times } = boot;
  const power = times.dark;
  const selfTest = power + times.power;
  const phosphor = selfTest + times.self_test;
  const splash = phosphor + times.splash_delay;
  const settle = splash + times.splash;
  const rise = share(time, phosphor, times.phosphor);
  const settling = share(time, settle, times.settle);
  const stages: [number, Stage][] = [
    [settle, STAGE.Settle],
    [splash, STAGE.Splash],
    [phosphor, STAGE.Phosphor],
    [selfTest, STAGE.SelfTest],
    [power, STAGE.Power],
  ];
  const counted = Math.floor((time - selfTest) / times.digits);
  return {
    board: share(time, power, times.power),
    phosphor: rise,
    lights: time < power ? 0 : time < selfTest ? 1 : lightCount,
    stage: stages.find(([start]) => time >= start)?.[1] ?? STAGE.Dark,
    scene: share(time, phosphor + times.logo_delay, times.logo_fade),
    splash: share(time, splash, times.splash_fade),
    frame: time >= splash ? Math.floor((time - splash) / (description?.splash.frame_time ?? 1)) : -1,
    count: time < power ? '' : time < selfTest ? EVERY_SEGMENT : String(Math.max(counted, 0)),
    cover: 1 - settling,
    isOver: time >= bootLength(boot),
  };
}

type Look = ReturnType<typeof bootLook>;

/** The look at a time into the shutdown: the window fading under the layer as some lights flicker, then the lights
 * going out one by one as the backlight fades, then the program's name settling into its glow. */
function shutdownLook(time: number, { shutdown }: UiBootDescription): Look {
  const dying = lightCount * shutdown.light_out;
  const fade = share(time, shutdown.flicker, dying);
  const stage = time < shutdown.flicker ? STAGE.Flicker : time < shutdown.flicker + dying ? STAGE.Dying : STAGE.Glow;
  return {
    ...OFF_LOOK,
    phosphor: 1 - fade,
    lights: Math.ceil(lightCount * (1 - fade)),
    stage,
    count: fade < 1 ? shownCount : '',
    cover: share(time, 0, shutdown.flicker),
    isOver: time >= shutdown.flicker + dying + shutdown.glow,
  };
}

const OFF_LOOK: Look = {
  board: 1,
  phosphor: 0,
  lights: 0,
  stage: STAGE.Off,
  scene: 0,
  splash: 0,
  frame: -1,
  count: '',
  cover: 1,
  isOver: false,
};

function now(): number {
  return frozenAt ?? performance.now() - startedAt;
}

/** The panes' boxes now, the main glass first. */
function panes(): DOMRect[] {
  const main = document.querySelector(MAIN_PANE);
  const others = [...document.querySelectorAll(OTHER_PANES)];
  return [main, ...others].flatMap((pane) => (pane ? [pane.getBoundingClientRect()] : []));
}

/** The panes as one clip path of rounded boxes. */
function clipPath(boxes: DOMRect[], corner: number): string {
  const box = ({ left: x, top: y, width: w, height: h }: DOMRect) =>
    `M${x + corner} ${y}H${x + w - corner}A${corner} ${corner} 0 0 1 ${x + w} ${y + corner}V${y + h - corner}` +
    `A${corner} ${corner} 0 0 1 ${x + w - corner} ${y + h}H${x + corner}A${corner} ${corner} 0 0 1 ${x} ${y + h - corner}` +
    `V${y + corner}A${corner} ${corner} 0 0 1 ${x + corner} ${y}Z`;
  return `path('${boxes.map(box).join('')}')`;
}

/** The layer: the board under the panes, then each pane's glass, the main glass with its dots. */
function Layer({ look, boot }: { look: Look; boot: UiBootDescription }) {
  const boxes = panes();
  const corner = parseFloat(getComputedStyle(document.documentElement).getPropertyValue('--glass-corner')) || 0;
  const style = {
    '--board-lit': look.board,
    '--phosphor': look.phosphor,
    '--lights-on': look.lights,
    '--cover': look.cover,
    '--tilt-x': tilt.x,
    '--tilt-y': tilt.y,
    '--boot-blink': `${boot.times.blink}ms`,
  };
  return (
    <div class="boot" data-stage={look.stage} style={style}>
      <div class="boot-board" style={{ clipPath: clipPath(boxes, corner) }}>
        <div class="board">
          <img class="board-picture" src={boardPicture} alt="" />
          <div class="board-live" dangerouslySetInnerHTML={{ __html: liveArt }} />
        </div>
      </div>
      {boxes.map((box, at) => (
        <div
          class="boot-pane"
          style={{
            left: `${box.left}px`,
            top: `${box.top}px`,
            width: `${box.width}px`,
            height: `${box.height}px`,
            '--pane-height': `${box.height}px`,
          }}
        >
          <div class="well-top" />
          <div class="well-right" />
          {at === 0 && <canvas class="boot-dots" />}
          <div class="boot-sheen" />
        </div>
      ))}
    </div>
  );
}

/** The red display's digits: a count's last digits, each lit by its segments, or every segment as it tests itself. */
function showCount(count: string): void {
  if (count === shownCount) {
    return;
  }
  shownCount = count;
  const digits = [...document.querySelectorAll('.boot .display-digit')];
  const shown = count === EVERY_SEGMENT ? digits.map(() => EVERY_SEGMENT) : lastDigits(count, digits.length);
  digits.forEach((digit, at) => {
    for (const segment of digit.querySelectorAll<SVGElement>('.segment')) {
      segment.classList.toggle('lit', shown[at].includes(segment.dataset.segment ?? ''));
    }
  });
}

/** A count's last digits as each digit's segments, as many as the display has, the count's leading zeros shown. */
function lastDigits(count: string, digits: number): string[] {
  if (!count) {
    return new Array<string>(digits).fill('');
  }
  const number = Number(count) % DECIMAL ** digits;
  return characters(String(number).padStart(digits, '0')).map((digit) => DIGIT_SEGMENTS[Number(digit)]);
}

/** Draws the layer, or nothing, in the page's element for the boot. */
function renderLayer(layer: ComponentChild): void {
  const root = document.getElementById(ROOT_ID);
  if (root) {
    render(layer, root);
  }
}

function draw(): void {
  if (!mode || !description) {
    return;
  }
  const drawnNow = performance.now();
  if (frameAt !== null && drawnNow - frameAt > longestFrame) {
    [longestFrame, longestFrameAt] = [drawnNow - frameAt, now()];
  }
  frameAt = drawnNow;
  const time = now();
  const look =
    mode === MODE.Boot
      ? bootLook(time, description)
      : mode === MODE.Shutdown
        ? shutdownLook(time, description)
        : OFF_LOOK;
  if (look.isOver) {
    finish();
    return;
  }
  renderLayer(<Layer look={look} boot={description} />);
  const { frames } = description.splash;
  const frame = look.frame >= 0 ? frames[Math.min(look.frame, frames.length - 1)] : null;
  const canvas = document.querySelector<HTMLCanvasElement>('.boot-dots');
  const dots = { grid: look.phosphor, scene: look.scene, splash: look.splash };
  if (canvas) {
    paintDots(canvas, dots, frame, description.splash);
  }
  showCount(look.count);
  if (look.stage === STAGE.Glow) {
    document.documentElement.dataset.power = MODE.Off;
  }
  // The box that is off stands still, drawn again only as the pointer moves.
  if (mode !== MODE.Off) {
    requestAnimationFrame(draw);
  }
}

/** The program's name glows while the box turns on and while it is off, settling into its glow at a shutdown's end. */
function begin(next: Mode, boot: UiBootDescription): void {
  mode = next;
  startedAt = performance.now();
  const rootStyle = document.documentElement.style;
  rootStyle.setProperty('--power-glow-time', `${boot.shutdown.glow}ms`);
  if (next === MODE.Shutdown) {
    delete document.documentElement.dataset.power;
  } else {
    document.documentElement.dataset.power = next;
  }
  [frameAt, longestFrame, longestFrameAt] = [null, 0, 0];
  clearTimeout(failsafe);
  if (next === MODE.Boot) {
    failsafe = setTimeout(endStalledBoot, bootLength(boot) + FAILSAFE_GRACE);
  }
  requestAnimationFrame(draw);
}

/** The boot still playing after its time is up, its drawing stalled or broken, ended in the window; one whose clock
 * the test door stopped plays on. */
function endStalledBoot(): void {
  if (mode === MODE.Boot && frozenAt === null) {
    finish();
  }
}

/** The box off: the program is asked to close, as the window's close button asks, so that it quits for good. */
function switchedOff(): void {
  pending = perform({ kind: 'Closing' });
}

/** The boot ends in the window, the shutdown in the box off. */
function finish(): void {
  frozenAt = null;
  if (mode === MODE.Shutdown) {
    mode = MODE.Off;
    document.documentElement.dataset.power = mode;
    requestAnimationFrame(draw);
    switchedOff();
    return;
  }
  mode = null;
  clearTimeout(failsafe);
  shownCount = '';
  endedAt = performance.now();
  delete document.documentElement.dataset.power;
  renderLayer(null);
}

function isMotionReduced(): boolean {
  return window.matchMedia(REDUCED_MOTION).matches;
}

/** Turns the box on or off as the window says: the boot from the first description; the shutdown when the power
 * button switches it off, for good. */
export function power(boot: UiBootDescription | null, isOff: boolean): void {
  drawnAt ??= performance.now();
  if (boot) {
    description = boot;
    // SOUND: the wiring stage starts the startup sound here, as the box turns on.
    if (!isMotionReduced()) {
      begin(MODE.Boot, boot);
    }
    return;
  }
  if (!description) {
    return;
  }
  if (isOff && mode !== MODE.Shutdown && mode !== MODE.Off) {
    // SOUND: the wiring stage starts the shutdown sound here, as the box turns off.
    begin(isMotionReduced() ? MODE.Off : MODE.Shutdown, description);
    if (isMotionReduced()) {
      switchedOff();
    }
  }
}

/** A key or a click: it skips the boot or the shutdown to its end, and does nothing to the box that is off; it
 * reaches nothing under the layer. */
function onInput(event: Event): void {
  if (!mode) {
    return;
  }
  event.preventDefault();
  event.stopImmediatePropagation();
  if (mode !== MODE.Off) {
    finish();
  }
}

/** The board tilts toward the pointer: each way from -1 at one edge of the window to 1 at the other. */
function onPointerMove(event: PointerEvent): void {
  const tiltAt = (at: number, size: number) => (at / size) * TILT_RANGE - 1;
  tilt = { x: tiltAt(event.clientX, window.innerWidth), y: tiltAt(event.clientY, window.innerHeight) };
  if (mode === MODE.Off) {
    draw();
  }
}

/** Listens before the page's own inputs, so that a key or a click during the boot reaches only it. */
export function listenForBoot(): void {
  window.addEventListener('keydown', onInput, { capture: true });
  window.addEventListener('pointerdown', onInput, { capture: true });
  window.addEventListener('pointermove', onPointerMove);
}

/** Whether the title screen's dots fill the main glass; none where they are not drawn. */
function isTitleOnMainGlass(): boolean | null {
  const dots = document.querySelector('.boot-dots')?.getBoundingClientRect();
  const main = document.querySelector(MAIN_PANE)?.getBoundingClientRect();
  if (!dots || !main) {
    return null;
  }
  const corners = (box: DOMRect) => [box.left, box.top, box.right, box.bottom].map(Math.round).join();
  return corners(dots) === corners(main);
}

/** The board's lights lit now, the power light first, as their place stands against how many are on. */
function lightsLit(): number {
  return [...document.querySelectorAll<HTMLElement>('.board .light')].filter((light) => {
    const style = getComputedStyle(light);
    return Number(style.getPropertyValue('--light')) < Number(style.getPropertyValue('--lights-on'));
  }).length;
}

/** What the boot is doing, for the test door, once a power request of its own is answered: its mode and stage,
 * how many of the board's lights are lit, whether the title screen's dots fill the main glass, when the first description was drawn and when the boot last ended,
 * and the longest wait between two of its frames since it last began, in the page's milliseconds. */
export async function bootReport(): Promise<object> {
  await pending;
  await new Promise((frame) => requestAnimationFrame(frame));
  return {
    mode,
    stage: document.querySelector<HTMLElement>('.boot')?.dataset.stage ?? null,
    lights_lit: lightsLit(),
    is_title_on_main_glass: isTitleOnMainGlass(),
    drawn_at: drawnAt,
    ended_at: endedAt,
    longest_frame: longestFrame,
    longest_frame_at: longestFrameAt,
  };
}

/** The boot's clock stopped at a time into what it plays, drawn there, for a picture. */
export async function stopBootAt(time: number): Promise<object> {
  await pending;
  frozenAt = time;
  await new Promise((frame) => requestAnimationFrame(() => requestAnimationFrame(frame)));
  return bootReport();
}

/** The boot's clock let run again, and what it plays let end. */
export async function letBootEnd(): Promise<object> {
  if (frozenAt !== null) {
    startedAt = performance.now() - frozenAt;
    frozenAt = null;
  }
  while (mode === MODE.Boot || mode === MODE.Shutdown) {
    await new Promise((frame) => requestAnimationFrame(frame));
  }
  return bootReport();
}
