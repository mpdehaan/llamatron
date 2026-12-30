// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
// The page's one listener for keys, one for pointers, one for the wheel and one for text typed. Each input goes to Rust
// as it is, naming the target or the action found on the element; nothing here decides what an input means. A scroll
// arrow and a chevron of tabs or of columns alone stay on the page, since how far an area is scrolled is the page's. A
// button on a target, such as a switch, is pressed once the click has put the cursor on its target. A click anywhere in
// the page or the sidebar gives that region the keys: Rust gives them on a target, and the region is sent first anywhere
// else (the filter box, a blank place, or a button, whose region is told apart, since a press on it is no press on the
// glass) but on a scroll arrow or chevron (1245). A press outside a window of settings is told first of all, and then
// does its own work. The web engine's own handling of a key is stopped (moving focus, scrolling, going back), except a
// Command chord's, which the menu bar acts on only when the page lets it go, and a key typed into a text box, which goes
// to the box, but for the keys Rust says it takes with Control or Command wherever the caret is; a click elsewhere
// leaves the box, but for the box of a file's name, whose caret goes where Rust says. The system's Edit items Cut, Copy
// and Paste reach the page as the web engine's clipboard events: they go to a text box, and anywhere else each goes to
// Rust as llamatron's action of the same name, not greyed only where Rust says that action applies. The system's Delete
// raises no event outside a text box. The pointer moving off both a dropdown marked to close so and the thing it opened
// from, the gap between them counted as on them, sends the dropdown's closing action. The pointer's place during a
// press is where a drag's block is drawn.
import { lastAnswer, send } from './bridge';
import { NAME_BOX } from './classNames';
import {
  type Command,
  CommandValues,
  KeyRegionValues,
  UiClickCountValues,
  type UiDragPhase,
  UiDragPhaseValues,
  type UiModifiers,
  UiPointerButtonValues,
  type UiSubwindowDescription,
  UiSubwindowDescriptionStates,
  type UiTargetId,
  type UiUserInput,
  UiUserInputKinds,
} from './generated/descriptions';
import { followPointer, startAtPointer } from './shell/DragBlock';
import { SETTINGS_WINDOW, SHADE, anchorOf } from './shell/Subwindow';
import { gridCell, markPointerOverHandle } from './widgets/room';
import { dragRowsBar, scrollRowsByWheel } from './widgets/RowsBar';
import { dragScrollBlock, scrollByChevron } from './widgets/scrolling';

/** The pointer's main button and the one that opens a menu, as the web engine numbers them. */
const MAIN_BUTTON = 0;
export const SECONDARY_BUTTON = 2;
const DOUBLE_CLICK = 2;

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
const SYSTEM_ITEMS = new Map<string, Command>([
  ['cut', CommandValues.Cut],
  ['copy', CommandValues.Copy],
  ['paste', CommandValues.Paste],
]);
const ASKING = 'before';

/** What Rust last said of the inputs: the system's items it takes where no text box has the caret; the keys it takes
 * with Control or Command held wherever the caret is, the menu bar taking every other Command chord; and the dialog or
 * the dropdown open. */
type InputsTaken = { systemItems: Command[]; chordKeys: string[]; subwindow: UiSubwindowDescription | null };
let taken: InputsTaken = { systemItems: [], chordKeys: [], subwindow: null };

export function takeInputs(described: InputsTaken): void {
  taken = described;
}

/** Whether a system's item is greyed, asked by the web engine: an answer refused means it is not. */
function onSystemItemAsked(event: Event): void {
  const action = SYSTEM_ITEMS.get(event.type.slice(ASKING.length));
  if (action && !isTextBox(document.activeElement) && taken.systemItems.includes(action)) {
    event.preventDefault();
  }
}

function onSystemItem(event: Event): void {
  const action = SYSTEM_ITEMS.get(event.type);
  if (!action || isTextBox(document.activeElement)) {
    return;
  }
  event.preventDefault();
  send({ kind: UiUserInputKinds.Action, action });
}

/** The keys that leave a text box for Rust: Up and Down, which move the keys to the region above or below; a box of one
 * line has no use of its own for them. */
const LEAVING_KEYS = ['ArrowUp', 'ArrowDown'];

/** ESC, which closes a dialog or a dropdown open over the page even while a text box has the caret. */
const CLOSING_KEY = 'Escape';
/** ENTER, which answers a dialog even while its box, such as a file's name, has the caret. */
const ANSWERING_KEY = 'Enter';

/** Tab, which leaves an area of several lines, where ENTER types a new line and the arrows move along the lines, and the
 * box of a file's name, sent to Rust as ESC is. */
const TAB_KEY = 'Tab';

/** Whether an element is the box a file's name is typed in, whose caret comes and goes only as Rust says that the keys
 * are in it. */
function isNameBox(element: EventTarget | null): element is HTMLInputElement {
  return element instanceof HTMLInputElement && element.classList.contains(NAME_BOX);
}

/** Whether a key pressed in a text box is Rust's rather than the box's own. */
function isLeavingBox(event: KeyboardEvent): boolean {
  const isDialogOpen = taken.subwindow?.state === UiSubwindowDescriptionStates.Open;
  const isDropdownOpen = taken.subwindow?.state === UiSubwindowDescriptionStates.Dropdown;
  const isClosing = event.key === CLOSING_KEY && (isDialogOpen || isDropdownOpen);
  if (event.target instanceof HTMLTextAreaElement) {
    return isClosing || event.key === TAB_KEY;
  }
  const isAnswering = event.key === ANSWERING_KEY && isDialogOpen;
  const isToButtons = event.key === TAB_KEY && isNameBox(event.target);
  return isClosing || isAnswering || isToButtons || LEAVING_KEYS.includes(event.key);
}

function sendKey(event: KeyboardEvent): void {
  event.preventDefault();
  send({ kind: UiUserInputKinds.Key, key: event.key, modifiers: modifiers(event), is_held: event.repeat });
}

function onKey(event: KeyboardEvent): void {
  if ((event.ctrlKey || event.metaKey) && taken.chordKeys.includes(event.key)) {
    sendKey(event);
    return;
  }
  if (event.metaKey || (isTextBox(event.target) && !isLeavingBox(event))) {
    return;
  }
  if (isTextBox(event.target) && !isNameBox(event.target)) {
    event.target.blur();
  }
  sendKey(event);
}

/** The place an element belongs to: itself or the nearest around it that has a target, or that takes the presses of
 * one, as the heading of a box does. */
export function targetElement(element: Element | null): HTMLElement | null {
  return element?.closest<HTMLElement>('[data-target], [data-press-target]') ?? null;
}

function targetId(element: HTMLElement): UiTargetId {
  return Number(element.dataset.target ?? element.dataset.pressTarget);
}

/** A drag in progress: the target it began on and its box then, which the steps are measured along even where the
 * target is drawn again, whether a step was sent, whether a step's answer or a frame is awaited, the pointer's latest
 * move, whether it is not yet sent, and the target last sent as the one under the pointer. */
type Drag = {
  element: HTMLElement;
  box: DOMRect;
  isMoving: boolean;
  isWaiting: boolean;
  isFrameAsked: boolean;
  latest: PointerEvent | null;
  isLatestSent: boolean;
  over: UiTargetId | null;
};
let drag: Drag | null = null;

/** The step of a drag, of the inputs Rust takes. */
type DragInput = Extract<UiUserInput, { kind: typeof UiUserInputKinds.Drag }>;

/** A step of a drag under way, as Rust takes it. */
function dragStep({ element, box }: Drag, phase: UiDragPhase, event: PointerEvent): DragInput {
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
 * steps never queue behind Rust; and sent again where the window drew another place under the pointer since, such as
 * the cells that are places to land on only during a drag, so that where it would land is what the pointer is on. */
function sendLatestMove(): void {
  if (!drag) {
    return;
  }
  drag.isFrameAsked = false;
  if (!drag.latest || drag.isWaiting) {
    return;
  }
  const step = dragStep(drag, drag.isMoving ? UiDragPhaseValues.Move : UiDragPhaseValues.Start, drag.latest);
  if (drag.isLatestSent && step.over === drag.over) {
    return;
  }
  Object.assign(drag, { isLatestSent: true, isWaiting: true, isMoving: true, over: step.over });
  send(step);
  void lastAnswer.then(() => {
    if (drag) {
      drag.isWaiting = false;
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

/** Whether an attribute's text is one of a generated set's names. */
function isNameOf<Name extends string>(names: Record<Name, Name>, text: string | undefined): text is Name {
  return text !== undefined && text in names;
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
  if (isNameOf(CommandValues, closing)) {
    send({ kind: UiUserInputKinds.Action, action: closing });
    return true;
  }
  const action = pressedButton(element)?.dataset.action;
  if (!isNameOf(CommandValues, action)) {
    return false;
  }
  send({ kind: clicks >= DOUBLE_CLICK ? UiUserInputKinds.SecondClick : UiUserInputKinds.Action, action });
  return true;
}

/** The text box with the caret left by a press anywhere else, the box of a file's name by none. */
function leaveTextBox(target: Element): void {
  const box = document.activeElement;
  if (isTextBox(box) && !isNameBox(box) && target !== box) {
    box.blur();
  }
}

/** Whether a press sends the region it is in before itself: anywhere but on a target, which Rust gives the keys to the
 * region of, and on or round a dialog, which a region's click would close before its own button, such as OK, is
 * pressed. */
function isRegionSentFirst(target: Element): boolean {
  const isOnTarget = targetElement(target) !== null && !isTextBox(target);
  return !isOnTarget && target.closest(`.${SHADE}`) === null;
}

/** The region a click with the main button gives the keys, where it is in one that is sent first. */
function sendRegion(event: PointerEvent, target: Element): void {
  const region = target.closest<HTMLElement>('[data-keys]')?.dataset.keys;
  if (event.button === MAIN_BUTTON && isNameOf(KeyRegionValues, region) && isRegionSentFirst(target)) {
    send({ kind: pressedButton(target) ? UiUserInputKinds.ButtonRegion : UiUserInputKinds.Region, region });
  }
}

/** A press outside the window of settings open told to Rust, with the action of the button it is on, before the press
 * does its own work: Rust says whether the window closes. */
function sendPressOutside(target: Element): void {
  const open = document.querySelector(`.${SETTINGS_WINDOW}`);
  if (open && !open.contains(target)) {
    const action = pressedButton(target)?.dataset.action;
    send({ kind: UiUserInputKinds.Outside, button_action: isNameOf(CommandValues, action) ? action : null });
  }
}

/** Whether a press is on a button that is on a target, such as a switch, pressed after its target. */
function isButtonOnTarget(event: PointerEvent, target: Element): boolean {
  const button = pressedButton(target);
  return event.button === MAIN_BUTTON && button !== null && (targetElement(target)?.contains(button) ?? false);
}

function pressTarget(element: HTMLElement, event: PointerEvent): void {
  const button = event.button === SECONDARY_BUTTON ? UiPointerButtonValues.Secondary : UiPointerButtonValues.Main;
  const clicks = event.detail >= DOUBLE_CLICK ? UiClickCountValues.Double : UiClickCountValues.Single;
  const cell = gridCell(element, event);
  send({ kind: UiUserInputKinds.Pointer, target: targetId(element), button, clicks, cell });
}

/** Begins a drag, which a press with the main button may become, but for a double click's, which opens what it opens,
 * a gauge's box among them. */
function startDrag(element: HTMLElement, event: PointerEvent): void {
  if (event.button !== MAIN_BUTTON || event.detail >= DOUBLE_CLICK) {
    return;
  }
  const box = element.getBoundingClientRect();
  const unsent = { isMoving: false, isWaiting: false, isFrameAsked: false, latest: null, isLatestSent: false };
  drag = { element, box, ...unsent, over: null };
  startAtPointer(event);
  element.setPointerCapture(event.pointerId);
}

function onPointerDown(event: PointerEvent): void {
  const target = event.target;
  if (!(target instanceof Element)) {
    return;
  }
  leaveTextBox(target);
  sendPressOutside(target);
  if (dragRowsBar(event) || dragScrollBlock(event) || scrollByChevron(target)) {
    event.preventDefault();
    return;
  }
  sendRegion(event, target);
  if (isNameBox(target)) {
    pressTarget(target, event);
  }
  if (isTextBox(target)) {
    return;
  }
  const isAfterTarget = isButtonOnTarget(event, target);
  if (!isAfterTarget && pressButton(target, event.detail)) {
    event.preventDefault();
    return;
  }
  const element = targetElement(target);
  if (!element) {
    return;
  }
  event.preventDefault();
  pressTarget(element, event);
  if (isAfterTarget) {
    pressButton(target, event.detail);
  } else {
    startDrag(element, event);
  }
}

/** The web engine's own way of taking the caret from a box on a press elsewhere, stopped for the box of a file's name. */
function onMouseDown(event: MouseEvent): void {
  if (isNameBox(document.activeElement) && event.target !== document.activeElement) {
    event.preventDefault();
  }
}

/** The pointer moved off a dropdown that closes so and the thing it opened from, once it has been on them: the
 * dropdown's closing action sent, once. The gap between the two counts as on them, so that the pointer crossing it from
 * the one to the other leaves the dropdown open. */
function closeLeftDropdown(event: PointerEvent): void {
  const dropdown = document.querySelector<HTMLElement>('[data-leaving-closes]');
  const closing = dropdown?.dataset.leavingCloses;
  if (!dropdown || !isNameOf(CommandValues, closing) || dropdown.dataset.left !== undefined) {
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
  send({ kind: UiUserInputKinds.Action, action: closing });
}

function onPointerMove(event: PointerEvent): void {
  closeLeftDropdown(event);
  markPointerOverHandle(event);
  if (!drag) {
    return;
  }
  followPointer(event);
  Object.assign(drag, { latest: event, isLatestSent: false });
  askFrame();
}

/** A press let go: sent whether it moved or not, so that Rust tells a click let go where it began, such as a slow
 * second click, from a drag dropped. */
function onPointerEnd(event: PointerEvent): void {
  if (drag) {
    send(dragStep(drag, event.type === 'pointercancel' ? UiDragPhaseValues.Cancel : UiDragPhaseValues.End, event));
  }
  drag = null;
}

/** Text typed into a box, sent as it stands after each change. */
function onTyped(event: Event): void {
  const box = event.target;
  if (!isTextBox(box) || !box.dataset.target) {
    return;
  }
  send({ kind: UiUserInputKinds.Text, target: targetId(box), text: box.value });
}

export function listenForInputs(): void {
  window.addEventListener('keydown', onKey, { capture: true });
  window.addEventListener('input', onTyped);
  window.addEventListener('pointerdown', onPointerDown);
  window.addEventListener('mousedown', onMouseDown);
  window.addEventListener('pointermove', onPointerMove);
  window.addEventListener('pointerup', onPointerEnd);
  window.addEventListener('pointercancel', onPointerEnd);
  // Not passive, so that the web engine's own handling of the wheel is stopped where Rust scrolls the rows under it.
  window.addEventListener('wheel', scrollRowsByWheel, { passive: false });
  window.addEventListener('contextmenu', (event) => {
    event.preventDefault();
  });
  for (const item of SYSTEM_ITEMS.keys()) {
    window.addEventListener(item, onSystemItem);
    window.addEventListener(`${ASKING}${item}`, onSystemItemAsked);
  }
}
