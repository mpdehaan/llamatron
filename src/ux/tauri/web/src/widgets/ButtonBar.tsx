// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
// A bar of buttons, each an action: its icon, where it has one, the face a pattern editor's mark shows in its place (an
// icon and a text after it, the MIDI port's), and its title beside it; what it does and its key
// under the pointer; greyed where it does not apply, dim in the greyed ink where it is idle yet still pressed as any
// other (Save while nothing is unsaved), lit where it is on already, ringed where the keys' cursor is on it; a gap
// before each group. A press sends the action; whether it does anything is Rust's to say. Each button's element is its
// action's own (its key), so that a button the top bar hides leaves no other hidden once the bar's buttons change.
import { CURSOR } from '../classNames';
import { AvailabilityValues, type Command, type UiBarButton } from '../generated/descriptions';
import { ICON_DRAWINGS, Icon } from '../icons';

function buttonClass(button: UiBarButton, cursor: Command | null): string {
  const marks = {
    greyed: button.availability === AvailabilityValues.Disabled,
    lit: button.availability === AvailabilityValues.Active,
    idle: button.availability === AvailabilityValues.Idle,
    'group-start': button.starts_group,
    [CURSOR]: button.action === cursor,
  };
  return ['bar-button', ...Object.entries(marks).flatMap(([mark, isMarked]) => (isMarked ? [mark] : []))].join(' ');
}

/** The style sheet's token of the characters of the widest text a face can show, whose room its text takes. */
const FACE_CELLS_TOKEN = '--face-cells';

export function ButtonBar({ buttons, cursor = null }: { buttons: UiBarButton[]; cursor?: Command | null }) {
  return (
    <nav class="button-bar">
      {buttons.map((button) => {
        return (
          <span key={button.action} class={buttonClass(button, cursor)} data-action={button.action} title={button.hint}>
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
