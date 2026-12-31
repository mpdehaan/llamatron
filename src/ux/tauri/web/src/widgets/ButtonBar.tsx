// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
// A bar of buttons, each an action: its icon, where it has one, and its title beside it, or the face that a button of a
// global setting shows in place of both (an icon and a text, the step recording's); what it does and its key under the
// pointer; greyed where it does not apply, dim in the greyed ink where it is idle yet still pressed as any other
// (Delete on what cannot be deleted), with a turning mark in place of its word while what it acts on loads, lit where it
// is on already, ringed where the keys' cursor is on it; a gap before each group. A press sends the action, after putting
// the cursor on the button where the button is a place of the page; whether it does anything is Rust's to say. Each
// button's element is its action's own (its key), so that a button the top bar hides leaves no other hidden once the
// bar's buttons change.
import { CURSOR, GREYED } from '../classNames';
import {
  AvailabilityValues,
  type Command,
  type UiBarButton,
  type UiButtonFace,
  type UiPlacedButton,
  type UiTargetId,
} from '../generated/descriptions';
import { ICON_DRAWINGS, Icon } from '../icons';

function buttonClass(button: UiBarButton, cursor: Command | null): string {
  const marks = {
    [GREYED]: button.availability === AvailabilityValues.Disabled,
    lit: button.availability === AvailabilityValues.Active,
    idle: button.availability === AvailabilityValues.Idle,
    loading: button.availability === AvailabilityValues.Loading,
    'group-start': button.starts_group,
    [CURSOR]: button.action === cursor,
  };
  return ['bar-button', ...Object.entries(marks).flatMap(([mark, isMarked]) => (isMarked ? [mark] : []))].join(' ');
}

/** The style sheet's token of the characters of the widest text a face can show, whose room its text takes. */
const FACE_CELLS_TOKEN = '--face-cells';

function ButtonFace({ face }: { face: UiButtonFace }) {
  return (
    <>
      <Icon icon={ICON_DRAWINGS[face.icon]} />
      <span class="button-word of-setting" style={{ [FACE_CELLS_TOKEN]: face.widest_cells }}>
        {face.text}
      </span>
    </>
  );
}

function ButtonTitle({ button }: { button: UiBarButton }) {
  return (
    <>
      {button.icon && <Icon icon={ICON_DRAWINGS[button.icon]} />}
      <span class="button-word">{button.title}</span>
    </>
  );
}

/** The place on the page of each button is given where buttons are places of the page, as those at the foot of a tab's
 * settings, so that a press puts the cursor there before it acts. */
type ButtonBarShown = {
  buttons: UiBarButton[];
  cursor?: Command | null;
  targets?: Partial<Record<Command, UiTargetId>>;
};

export function ButtonBar({ buttons, cursor = null, targets = {} }: ButtonBarShown) {
  return (
    <nav class="button-bar">
      {buttons.map((button) => (
        <span
          key={button.action}
          class={buttonClass(button, cursor)}
          data-action={button.action}
          data-target={targets[button.action]}
          title={button.hint}
        >
          {button.face ? <ButtonFace face={button.face} /> : <ButtonTitle button={button} />}
        </span>
      ))}
    </nav>
  );
}

/** A bar whose buttons are places of the page, the one the keys' cursor is on ringed; nothing where it has none. */
export function PlacedButtonBar({ buttons, cursor }: { buttons: UiPlacedButton[]; cursor: UiTargetId | null }) {
  if (buttons.length === 0) {
    return null;
  }
  const targets = Object.fromEntries(buttons.map(({ target, button }) => [button.action, target]));
  const ringed = buttons.find(({ target }) => target === cursor)?.button.action ?? null;
  return <ButtonBar buttons={buttons.map(({ button }) => button)} cursor={ringed} targets={targets} />;
}
