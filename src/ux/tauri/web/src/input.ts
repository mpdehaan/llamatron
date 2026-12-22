// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
// The page's one listener for keys, one for pointers and one for text typed. Each input goes to Rust as it is,
// naming the target or the action found on the element; nothing here decides what an input means. A scroll arrow and
// a chevron of tabs or of columns alone stay on the page, since how far an area is scrolled is the page's. A button on
// a target, such as a switch's square, is pressed once the click has put the cursor on its target. A click
// anywhere in the page or the sidebar gives that region the keys: Rust gives them on a target, and the region is sent
// first anywhere else (the filter box, a blank place, or a button, whose region is told apart, since a press on it is
// no press on the glass) but on a scroll arrow or chevron (1245). The web
// engine's own handling of a key is stopped (moving focus, scrolling, going back), except a Command chord's, which the
// menu bar acts on only when the page lets it go, and a key typed into a text box, which the box keeps, but for the keys
// Rust says it takes with Control or Command wherever the caret is; a click elsewhere leaves the box. The system's Edit items Cut, Copy and Paste reach the page as the web engine's clipboard events: a
// text box keeps them, and anywhere else each goes to Rust as llamatron's action of the same name, not greyed only
// where Rust says that action applies. The system's Delete raises no event outside a text box. The pointer moving off
// both a dropdown marked to close so and the thing it opened from, the gap between them counted as on them, sends the
// dropdown's closing action. The pointer's place during a press is where a drag's label stands.
import { perform } from './bridge';
import {
  type Command,
  type UiDragPhase,
  type KeyRegion,
  type UiModifiers,
  type UiTargetId,
  type UiUserInput,
  UiUserInputKinds,
} from './generated/descriptions';
import { followPointer } from './shell/DragLabel';
import { SHADE, anchorOf } from './shell/Subwindow';
import { gridCell, markPointerOverHandle } from './widgets/room';
import { dragScrollBlock, scrollByChevron } from './widgets/scrolling';

/** When the last input's answer was applied, for the test door's timing. */
export let lastAnswer: Promise<number> = Promise.resolve(0);

/** The pointer's main button and the one that opens a menu, as the web engine numbers them. */
const MAIN_BUTTON = 0;
const SECONDARY_BUTTON = 2;
const DOUBLE_CLICK = 2;

export function send(input: UiUserInput): void {
  lastAnswer = perform(input);
}

function modifiers(event: KeyboardEvent | PointerEvent): UiModifiers {
  return { shift: event.shiftKey, control: event.ctrlKey, command: event.metaKey };
}

/** Whether an element is a text box, of one line or an area of several, which keeps every key typed into it, as a Mac's
 * text box does. */
function isTextBox(element: EventTarget | null): element is HTMLInputElement | HTMLTextAreaElement {
  return element instanceof HTMLInputElement || element instanceof HTMLTextAreaElement;
}

/** The system's Edit items, by the clipboard event the web engine raises when each is chosen, and the word before it
 * of the event it raises to ask whether the item is greyed. */
const SYSTEM_ITEMS: Readonly<Record<string, Command>> = { cut: 'Cut', copy: 'Copy', paste: 'Paste' };
const ASKING = 'before';

/** The system's items Rust takes where no text box has the caret, as its last description said. */
let systemItemsTaken: Command[] = [];

export function takeSystemItems(taken: Command[]): void {
  systemItemsTaken = taken;
}

/** Whether a system's item is greyed, asked by the web engine: an answer refused means it is not. */
function onSystemItemAsked(event: Event): void {
  const action = SYSTEM_ITEMS[event.type.slice(ASKING.length)];
  if (!isTextBox(document.activeElement) && systemItemsTaken.includes(action)) {
    event.preventDefault();
  }
}

function onSystemItem(event: Event): void {
  if (isTextBox(document.activeElement)) {
    return;
  }
  event.preventDefault();
  send({ kind: 'Action', action: SYSTEM_ITEMS[event.type] });
}

/** The keys that leave a text box for Rust: Up and Down, which move the keys to the region above or below; a box of one
 * line has no use of its own for them. */
const LEAVING_KEYS = ['ArrowUp', 'ArrowDown'];

/** ESC, which closes a dialog or a dropdown open over the page even while a text box has the caret. */
const CLOSING_KEY = 'Escape';
const OPEN_SUBWINDOW = '.subwindow, .dropdown';
/** ENTER, which answers a dialog even while its box, such as Save As's file name, has the caret. */
const ANSWERING_KEY = 'Enter';
const OPEN_DIALOG = '.subwindow';

/** Tab, which leaves an area of several lines, where ENTER types a new line and the arrows move along the lines, sent
 * to Rust as ESC is. */
const AREA_LEAVING_KEY = 'Tab';

/** The keys Rust takes with Control or Command held wherever the caret is, as its last description said; the menu bar
 * takes every other Command chord. */
let chordKeys: string[] = [];

export function takeChordKeys(taken: string[]): void {
  chordKeys = taken;
}

function onKey(event: KeyboardEvent): void {
  if ((event.ctrlKey || event.metaKey) && chordKeys.includes(event.key)) {
    event.preventDefault();
    send({ kind: 'Key', key: event.key, modifiers: modifiers(event), is_held: event.repeat });
    return;
  }
  const isArea = event.target instanceof HTMLTextAreaElement;
  const isLeavingArea = isArea && event.key === AREA_LEAVING_KEY;
  const isClosing = event.key === CLOSING_KEY && document.querySelector(OPEN_SUBWINDOW) !== null;
  const isAnswering = !isArea && event.key === ANSWERING_KEY && document.querySelector(OPEN_DIALOG) !== null;
  const isLeavingBox = (!isArea && LEAVING_KEYS.includes(event.key)) || isLeavingArea || isClosing || isAnswering;
  if (event.metaKey || (isTextBox(event.target) && !isLeavingBox)) {
    return;
  }
  if (isTextBox(event.target)) {
    event.target.blur();
  }
  event.preventDefault();
  send({ kind: 'Key', key: event.key, modifiers: modifiers(event), is_held: event.repeat });
}

/** The place an element belongs to: itself or the nearest around it that carries a target. */
export function targetElement(element: Element | null): HTMLElement | null {
  return element?.closest<HTMLElement>('[data-target]') ?? null;
}

function targetId(element: HTMLElement): UiTargetId {
  return Number(element.dataset.target);
}

/** A drag in progress: the target it began on and its box then, which the steps are measured along even where the
 * target is drawn again, whether a step was sent, whether a step's answer or a frame is awaited, and
 * the pointer's latest move not yet sent. */
type Drag = {
  element: HTMLElement;
  box: DOMRect;
  isMoving: boolean;
  isWaiting: boolean;
  isFrameAsked: boolean;
  waiting: PointerEvent | null;
};
let drag: Drag | null = null;

/** A step of a drag under way, as Rust takes it. */
function dragStep({ element, box }: Drag, phase: UiDragPhase, event: PointerEvent): UiUserInput {
  const over = targetElement(document.elementFromPoint(event.clientX, event.clientY));
  return {
    kind: UiUserInputKinds.Drag,
    target: targetId(element),
    phase,
    // A target drawn with no width or height, such as one scrolled out of its area, has no track to measure along.
    fraction: box.width > 0 ? (event.clientX - box.left) / box.width : 0,
    over: over ? targetId(over) : null,
    modifiers: modifiers(event),
    cell: gridCell(element, event),
  };
}

/** The pointer's latest move, sent at most once a frame and only when the last step's answer has come, so that the
 * steps never queue behind Rust. */
function sendLatestMove(): void {
  if (!drag) {
    return;
  }
  drag.isFrameAsked = false;
  const event = drag.waiting;
  if (!event || drag.isWaiting) {
    return;
  }
  drag.waiting = null;
  drag.isWaiting = true;
  send(dragStep(drag, drag.isMoving ? 'Move' : 'Start', event));
  drag.isMoving = true;
  void lastAnswer.then(() => {
    if (!drag) {
      return;
    }
    drag.isWaiting = false;
    if (drag.waiting) {
      askFrame();
    }
  });
}

function askFrame(): void {
  if (!drag || drag.isFrameAsked) {
    return;
  }
  drag.isFrameAsked = true;
  requestAnimationFrame(sendLatestMove);
}

/** The button an element is or stands in, such as one of a bar or an entry of the legend. */
function pressedButton(element: Element): HTMLElement | null {
  return element.closest<HTMLElement>('[data-action]');
}

/** A button of a bar pressed: its action sent, or on the second click of a double click the second click sent, which
 * Rust answers as the action declares; false where the element is no such button. */
function pressButton(element: Element, clicks: number): boolean {
  // A click on the glass round a dialog, outside the dialog, does the dialog's closing action.
  const closing = element instanceof HTMLElement ? element.dataset.closingAction : undefined;
  if (closing) {
    send({ kind: 'Action', action: closing as Command });
    return true;
  }
  const button = pressedButton(element);
  if (!button) {
    return false;
  }
  const kind = clicks >= DOUBLE_CLICK ? UiUserInputKinds.SecondClick : UiUserInputKinds.Action;
  send({ kind, action: button.dataset.action as Command });
  return true;
}

/** The region a click with the main button gives the keys, where it is in one. */
function clickedRegion(event: PointerEvent, target: Element): KeyRegion | undefined {
  if (event.button !== MAIN_BUTTON) {
    return undefined;
  }
  return target.closest<HTMLElement>('[data-keys]')?.dataset.keys as KeyRegion | undefined;
}

function onPointerDown(event: PointerEvent): void {
  if (!(event.target instanceof Element)) {
    return;
  }
  const target = event.target;
  if (isTextBox(document.activeElement) && target !== document.activeElement) {
    document.activeElement.blur();
  }
  const isScrolled = dragScrollBlock(event) || scrollByChevron(target);
  if (isScrolled) {
    event.preventDefault();
    return;
  }
  // A click on a target is sent alone, Rust giving the keys to its region; anywhere else the region is sent first, but
  // inside an open subwindow, where a region's click would close it before its own button, such as OK, is pressed, and
  // on the glass round a dialog, whose own closing action closes it.
  const region = clickedRegion(event, target);
  const element = targetElement(target);
  const isInSubwindow = target.closest(`${OPEN_SUBWINDOW}, .${SHADE}`) !== null;
  if (region && !isInSubwindow && (!element || isTextBox(target))) {
    const kind = pressedButton(target) ? UiUserInputKinds.ButtonRegion : UiUserInputKinds.Region;
    send({ kind, region });
  }
  if (isTextBox(target)) {
    return;
  }
  const isButtonOnTarget = event.button === MAIN_BUTTON && (element?.contains(pressedButton(target)) ?? false);
  if (!isButtonOnTarget && pressButton(target, event.detail)) {
    event.preventDefault();
    return;
  }
  if (!element) {
    return;
  }
  event.preventDefault();
  const button = event.button === SECONDARY_BUTTON ? 'Secondary' : 'Main';
  const clicks = event.detail >= DOUBLE_CLICK ? 'Double' : 'Single';
  const cell = gridCell(element, event);
  send({ kind: 'Pointer', target: targetId(element), button, clicks, cell });
  if (isButtonOnTarget) {
    pressButton(target, event.detail);
    return;
  }
  // A double click opens what it opens, a gauge's box among them, and starts no drag.
  if (event.button !== MAIN_BUTTON || clicks === 'Double') {
    return;
  }
  const box = element.getBoundingClientRect();
  drag = { element, box, isMoving: false, isWaiting: false, isFrameAsked: false, waiting: null };
  element.setPointerCapture(event.pointerId);
}

/** The pointer moved off a dropdown that closes so and the thing it opened from, once it has been on them: the
 * dropdown's closing action sent, once. The gap between the two counts as on them, so that the pointer crossing it from
 * the one to the other leaves the dropdown open. */
function closeLeftDropdown(event: PointerEvent): void {
  const dropdown = document.querySelector<HTMLElement>('.dropdown[data-leaving-closes]');
  const closing = dropdown?.dataset.leavingCloses;
  if (!dropdown || !closing || dropdown.dataset.left !== undefined) {
    return;
  }
  const anchor = dropdown.dataset.anchor ? anchorOf(dropdown.dataset.anchor) : null;
  const boxes = [dropdown, anchor].flatMap((element) => (element ? [element.getBoundingClientRect()] : []));
  const isOn =
    event.clientX >= Math.min(...boxes.map((box) => box.left)) &&
    event.clientX <= Math.max(...boxes.map((box) => box.right)) &&
    event.clientY >= Math.min(...boxes.map((box) => box.top)) &&
    event.clientY <= Math.max(...boxes.map((box) => box.bottom));
  if (isOn) {
    dropdown.dataset.entered = '';
  }
  if (isOn || dropdown.dataset.entered === undefined) {
    return;
  }
  dropdown.dataset.left = '';
  send({ kind: 'Action', action: closing as Command });
}

function onPointerMove(event: PointerEvent): void {
  closeLeftDropdown(event);
  markPointerOverHandle(event);
  if (!drag) {
    return;
  }
  followPointer(event);
  drag.waiting = event;
  askFrame();
}

/** A press let go: sent whether it moved or not, so that Rust tells a click let go where it began, such as a slow
 * second click, from a drag dropped. */
function onPointerEnd(event: PointerEvent): void {
  if (drag) {
    send(dragStep(drag, event.type === 'pointercancel' ? 'Cancel' : 'End', event));
  }
  drag = null;
}

/** Text typed into a box, sent as it stands after each change. */
function onTyped(event: Event): void {
  const box = event.target;
  if (!isTextBox(box) || !box.dataset.target) {
    return;
  }
  send({ kind: 'Text', target: targetId(box), text: box.value });
}

export function listenForInputs(): void {
  window.addEventListener('keydown', onKey, { capture: true });
  window.addEventListener('input', onTyped);
  window.addEventListener('pointerdown', onPointerDown);
  window.addEventListener('pointermove', onPointerMove);
  window.addEventListener('pointerup', onPointerEnd);
  window.addEventListener('pointercancel', onPointerEnd);
  window.addEventListener('contextmenu', (event) => {
    event.preventDefault();
  });
  for (const item of Object.keys(SYSTEM_ITEMS)) {
    window.addEventListener(item, onSystemItem);
    window.addEventListener(`${ASKING}${item}`, onSystemItemAsked);
  }
}
