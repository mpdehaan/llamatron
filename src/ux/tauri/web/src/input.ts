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
// raises no event outside a text box. The pointer's place during a press is where a drag's block is drawn.
import { lastAnswer, send } from './bridge';
import { DROPDOWN, KEYS_BOX, LEGEND_KEY, SUBWINDOW } from './classNames';
import {
  type Command,
  CommandValues,
  KeyRegionValues,
  type UiClickCount,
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
import { elementBesideEdge, isAtWindowEdge } from './shell/caseEdge';
import { followPointer, startAtPointer } from './shell/DragBlock';
import { scrollAtPointer, stopScrolling } from './shell/dragScroll';
import { SETTINGS_WINDOW, SHADE } from './shell/Subwindow';
import { gridCell, markPointerOverHandle } from './widgets/room';
import { dragRowsMap, scrollRowsByWheel } from './widgets/RowsMap';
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

/** Tab, which leaves an area of several lines, where ENTER types a new line and the arrows move along the lines, and
 * a box whose caret is Rust's to give, sent to Rust as ESC is. */
const TAB_KEY = 'Tab';

/** Whether an element is a box whose caret comes and goes only as Rust says that the keys are in it, such as the one a
 * file's name is typed in. */
function isKeysBox(element: EventTarget | null): element is HTMLInputElement {
  return element instanceof HTMLInputElement && element.classList.contains(KEYS_BOX);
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
  const isToButtons = event.key === TAB_KEY && isKeysBox(event.target);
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
  if (isTextBox(event.target) && !isKeysBox(event.target)) {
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

/** What a press is on. The glass around a dialog is over the legend, whose keys take a press all the same, since they
 * are the dialog's. */
function pressedElement(event: PointerEvent): EventTarget | null {
  const { target, clientX, clientY } = event;
  if (!(target instanceof Element)) {
    return target;
  }
  if (isAtWindowEdge(target, clientX, clientY)) {
    return elementBesideEdge(clientX, clientY) ?? target;
  }
  if (!target.matches(`.${SHADE}`)) {
    return target;
  }
  const under = document.elementsFromPoint(clientX, clientY);
  return under.find((element) => element.closest(`.${LEGEND_KEY}`)) ?? target;
}

/** Whether a press is on a key of the legend that the window, the dialog or the dropdown open has, which is still open
 * as the key does its work. */
function isKeyOfWindow(target: Element): boolean {
  const isWindowOpen = document.querySelector(`.${SUBWINDOW}, .${DROPDOWN}`) !== null;
  return isWindowOpen && target.closest(`.${LEGEND_KEY}`) !== null;
}

function isSecondClick(event: PointerEvent): boolean {
  return event.detail >= DOUBLE_CLICK;
}

function clickCount(isDouble: boolean): UiClickCount {
  return isDouble ? UiClickCountValues.Double : UiClickCountValues.Single;
}

/** Whether the element is a button, or the glass around a dialog, whose action the press sends. */
function pressButton(element: Element, event: PointerEvent): boolean {
  const closing = element instanceof HTMLElement ? element.dataset.closingAction : undefined;
  if (isNameOf(CommandValues, closing)) {
    // The first click of a double click may have opened this dialog, which the second one must not close.
    if (!isSecondClick(event)) {
      send({ kind: UiUserInputKinds.Action, action: closing });
    }
    return true;
  }
  const action = pressedButton(element)?.dataset.action;
  if (!isNameOf(CommandValues, action)) {
    return false;
  }
  if (element.closest(`.${LEGEND_KEY}`)) {
    send({ kind: UiUserInputKinds.Legend, action, clicks: clickCount(isSecondClick(event)) });
    return true;
  }
  send({ kind: isSecondClick(event) ? UiUserInputKinds.SecondClick : UiUserInputKinds.Action, action });
  return true;
}

/** The text box with the caret left by a press anywhere else, one whose caret is Rust's to give by none. */
function leaveTextBox(target: Element): void {
  const box = document.activeElement;
  if (isTextBox(box) && !isKeysBox(box) && target !== box) {
    box.blur();
  }
}

/** Whether a press sends the region it is in before itself: anywhere but on a target, which Rust gives the keys to the
 * region of, and on or round a dialog or on one of its keys in the legend, which a region's click would close before its
 * own button, such as OK, is pressed. */
function isRegionSentFirst(target: Element): boolean {
  const isOnTarget = targetElement(target) !== null && !isTextBox(target);
  return !isOnTarget && target.closest(`.${SHADE}`) === null && !isKeyOfWindow(target);
}

/** The region a click with the main button gives the keys, where it is in one that is sent first. */
function sendRegion(event: PointerEvent, target: Element): void {
  const region = target.closest<HTMLElement>('[data-keys]')?.dataset.keys;
  if (event.button === MAIN_BUTTON && isNameOf(KeyRegionValues, region) && isRegionSentFirst(target)) {
    send({ kind: pressedButton(target) ? UiUserInputKinds.ButtonRegion : UiUserInputKinds.Region, region });
  }
}

/** A press outside the window of settings that is open and off its keys in the legend, sent before the press does its own
 * work. The second click of a double click sends none, since its first click may have opened the window. */
function sendPressOutside(event: PointerEvent, target: Element): void {
  const open = document.querySelector(`.${SETTINGS_WINDOW}`);
  if (open && !open.contains(target) && !isKeyOfWindow(target) && !isSecondClick(event)) {
    const action = pressedButton(target)?.dataset.action;
    send({ kind: UiUserInputKinds.Outside, button_action: isNameOf(CommandValues, action) ? action : null });
  }
}

/** Whether a press is on a button that is on a target, such as a switch, pressed after its target. */
function isButtonOnTarget(event: PointerEvent, target: Element): boolean {
  const button = pressedButton(target);
  return event.button === MAIN_BUTTON && button !== null && (targetElement(target)?.contains(button) ?? false);
}

/** A press on a target. A press on a button that is on the target only puts the cursor on the target, once for each
 * click, since the button takes the double click. */
function pressTarget(element: HTMLElement, event: PointerEvent, isOnButton = false): void {
  const button = event.button === SECONDARY_BUTTON ? UiPointerButtonValues.Secondary : UiPointerButtonValues.Main;
  const clicks = clickCount(isSecondClick(event) && !isOnButton);
  const cell = gridCell(element, event);
  send({ kind: UiUserInputKinds.Pointer, target: targetId(element), button, clicks, cell });
}

/** Begins a drag, which a press with the main button may become, but for a double click's, which opens what it opens,
 * a gauge's box among them. */
function startDrag(element: HTMLElement, event: PointerEvent): void {
  if (event.button !== MAIN_BUTTON || isSecondClick(event)) {
    return;
  }
  const box = element.getBoundingClientRect();
  const unsent = { isMoving: false, isWaiting: false, isFrameAsked: false, latest: null, isLatestSent: false };
  drag = { element, box, ...unsent, over: null };
  startAtPointer(event);
  element.setPointerCapture(event.pointerId);
}

function onPointerDown(event: PointerEvent): void {
  const target = pressedElement(event);
  if (!(target instanceof Element)) {
    return;
  }
  leaveTextBox(target);
  sendPressOutside(event, target);
  if (dragRowsMap(event) || dragScrollBlock(event) || scrollByChevron(target)) {
    event.preventDefault();
    return;
  }
  sendRegion(event, target);
  if (isKeysBox(target)) {
    pressTarget(target, event);
  }
  if (isTextBox(target)) {
    return;
  }
  const isAfterTarget = isButtonOnTarget(event, target);
  if (!isAfterTarget && pressButton(target, event)) {
    event.preventDefault();
    return;
  }
  const element = targetElement(target);
  if (!element) {
    return;
  }
  event.preventDefault();
  pressTarget(element, event, isAfterTarget);
  if (isAfterTarget) {
    pressButton(target, event);
  } else {
    startDrag(element, event);
  }
}

/** The web engine's own way of taking the caret from a box on a press elsewhere, stopped for a box whose caret is Rust's
 * to give. */
function onMouseDown(event: MouseEvent): void {
  if (isKeysBox(document.activeElement) && event.target !== document.activeElement) {
    event.preventDefault();
  }
}

function onPointerMove(event: PointerEvent): void {
  markPointerOverHandle(event);
  if (!drag) {
    return;
  }
  followPointer(event);
  scrollAtPointer(event);
  Object.assign(drag, { latest: event, isLatestSent: false });
  askFrame();
}

/** A press let go: sent whether it moved or not, so that Rust tells a click let go where it began, such as a slow
 * second click, from a drag dropped. */
function onPointerEnd(event: PointerEvent): void {
  stopScrolling();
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
