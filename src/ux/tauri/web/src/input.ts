// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
// The page's one listener for keys and one for pointers. Each input goes to Rust as it is, naming the target found on
// the element; nothing here decides what an input means. A scroll arrow alone stays on the page, since how far an
// area is scrolled is the page's. The web engine's own handling of a key is stopped (moving
// focus, scrolling, going back), except a Command chord's, which the menu bar acts on only when the page lets it go.
import { perform } from './bridge';
import type { DragPhase, Modifiers, TargetId, UserInput } from './generated/descriptions';
import { scrollByArrow } from './widgets/scrolling';

/** When the last input's answer was applied, for the test door's timing. */
export let lastAnswer: Promise<number> = Promise.resolve(0);

/** The pointer's main button and the one that opens a menu, as the web engine numbers them. */
const MAIN_BUTTON = 0;
const SECONDARY_BUTTON = 2;
const DOUBLE_CLICK = 2;

function send(input: UserInput): void {
  lastAnswer = perform(input);
}

function modifiers(event: KeyboardEvent | PointerEvent): Modifiers {
  return { shift: event.shiftKey, control: event.ctrlKey, alt: event.altKey, command: event.metaKey };
}

function onKey(event: KeyboardEvent): void {
  if (event.metaKey) return;
  event.preventDefault();
  send({ kind: 'Key', key: event.key, code: event.code, modifiers: modifiers(event) });
}

function targetElement(element: Element | null): HTMLElement | null {
  return element?.closest<HTMLElement>('[data-target]') ?? null;
}

function targetId(element: HTMLElement): TargetId {
  return Number(element.dataset.target);
}

/** A drag in progress: the target it began on, where it began, whether a step was sent, whether a step's answer or a
 * frame is awaited, and the pointer's latest move not yet sent. */
type Drag = {
  element: HTMLElement;
  startY: number;
  isMoving: boolean;
  isWaiting: boolean;
  isFrameAsked: boolean;
  waiting: PointerEvent | null;
};
let drag: Drag | null = null;

function dragStep(phase: DragPhase, event: PointerEvent): UserInput {
  const { element, startY } = drag!;
  const box = element.getBoundingClientRect();
  const over = targetElement(document.elementFromPoint(event.clientX, event.clientY));
  return {
    kind: 'Drag',
    target: targetId(element),
    phase,
    fraction: Math.min(1, Math.max(0, (event.clientX - box.left) / box.width)),
    rows: Math.round((event.clientY - startY) / box.height),
    over: over ? targetId(over) : null,
    modifiers: modifiers(event),
  };
}

/** The pointer's latest move, sent at most once a frame and only when the last step's answer has come, so that the
 * steps never queue behind Rust. */
function sendLatestMove(): void {
  if (!drag) return;
  drag.isFrameAsked = false;
  const event = drag.waiting;
  if (!event || drag.isWaiting) return;
  drag.waiting = null;
  drag.isWaiting = true;
  send(dragStep(drag.isMoving ? 'Move' : 'Start', event));
  drag.isMoving = true;
  void lastAnswer.then(() => {
    if (!drag) return;
    drag.isWaiting = false;
    if (drag.waiting) askFrame();
  });
}

function askFrame(): void {
  if (!drag || drag.isFrameAsked) return;
  drag.isFrameAsked = true;
  requestAnimationFrame(sendLatestMove);
}

function onPointerDown(event: PointerEvent): void {
  if (event.target instanceof Element && scrollByArrow(event.target)) return;
  const element = targetElement(event.target as Element | null);
  if (!element) return;
  event.preventDefault();
  const button = event.button === SECONDARY_BUTTON ? 'Secondary' : 'Main';
  const clicks = event.detail >= DOUBLE_CLICK ? 'Double' : 'Single';
  send({ kind: 'Pointer', target: targetId(element), button, clicks, modifiers: modifiers(event) });
  if (event.button !== MAIN_BUTTON) return;
  drag = { element, startY: event.clientY, isMoving: false, isWaiting: false, isFrameAsked: false, waiting: null };
  element.setPointerCapture(event.pointerId);
}

function onPointerMove(event: PointerEvent): void {
  if (!drag) return;
  drag.waiting = event;
  askFrame();
}

function onPointerEnd(event: PointerEvent): void {
  if (drag && (drag.isMoving || drag.waiting)) {
    send(dragStep(event.type === 'pointercancel' ? 'Cancel' : 'End', event));
  }
  drag = null;
}

export function listenForInputs(): void {
  window.addEventListener('keydown', onKey, { capture: true });
  window.addEventListener('pointerdown', onPointerDown);
  window.addEventListener('pointermove', onPointerMove);
  window.addEventListener('pointerup', onPointerEnd);
  window.addEventListener('pointercancel', onPointerEnd);
  window.addEventListener('contextmenu', (event) => event.preventDefault());
}
