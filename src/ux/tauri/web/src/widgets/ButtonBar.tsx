// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
// A bar of buttons, each an action: its icon, where it has one, the face a pattern editor's mark shows in its place (an
// icon and a text after it, the MIDI port's), and its title beside it; what it does and its key under the pointer;
// greyed where it does not apply, dim in the greyed ink where it is idle yet still pressed as any other (the MIDI mark
// while Recording is off), with a turning mark in place of its word while what it acts on loads, lit where it is on
// already, ringed where the keys' cursor is on it; a gap before each group. A press sends the action, after putting the
// cursor on the button where the button is a place of the page; whether it does anything is Rust's to say. Each
// button's element is its action's own (its key), so that a button the top bar hides leaves no other hidden once the
// bar's buttons change.
import { CURSOR, GREYED } from '../classNames';
import { AvailabilityValues, type Command, type UiBarButton, type UiTargetId } from '../generated/descriptions';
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

/** The buttons of a bar, the one of the keys' cursor, and the place on the page each is where buttons are places of the
 * page, as those at the foot of a tab's settings, so that a press puts the cursor there before it acts. */
type ButtonBarShown = {
  buttons: UiBarButton[];
  cursor?: Command | null;
  targets?: Partial<Record<Command, UiTargetId>>;
};

export function ButtonBar({ buttons, cursor = null, targets = {} }: ButtonBarShown) {
  return (
    <nav class="button-bar">
      {buttons.map((button) => {
        return (
          <span
            key={button.action}
            class={buttonClass(button, cursor)}
            data-action={button.action}
            data-target={targets[button.action]}
            title={button.hint}
          >
            {button.icon && <Icon icon={ICON_DRAWINGS[button.icon]} />}
            {button.face && (
              <span class="button-face">
                <Icon icon={ICON_DRAWINGS[button.face.icon]} />
                <span class="face-text" style={{ [FACE_CELLS_TOKEN]: button.face.widest_cells }}>
                  {button.face.text}
                </span>
              </span>
            )}
            <span class="button-word">{button.title}</span>
          </span>
        );
      })}
    </nav>
  );
}
