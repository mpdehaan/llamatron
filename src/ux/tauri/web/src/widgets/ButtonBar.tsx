// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
// A bar of buttons, each an action: its icon, where it has one, the face the top bar shows in its place, where it has
// one (an icon and a text after it, "← Esc"), and its title beside it; what it does and its key
// under the pointer; greyed where it does not apply, dim in the greyed ink where it is idle yet still pressed as any
// other (Save while nothing is unsaved), lit where it is on already, ringed where the keys' cursor is on it; a gap
// before each group. A press sends the action; whether it does anything is Rust's to say.
import { AvailabilityValues, type Command, type UiBarButton } from '../generated/descriptions';
import { ICON_DRAWINGS, Icon } from '../icons';

function buttonClass(button: UiBarButton, cursor: Command | null): string {
  const marks = {
    greyed: button.availability === AvailabilityValues.Disabled,
    lit: button.availability === AvailabilityValues.Active,
    idle: button.availability === AvailabilityValues.Idle,
    'group-start': button.starts_group,
    cursor: button.action === cursor,
  };
  return ['bar-button', ...Object.entries(marks).flatMap(([mark, isMarked]) => (isMarked ? [mark] : []))].join(' ');
}

export function ButtonBar({ buttons, cursor = null }: { buttons: UiBarButton[]; cursor?: Command | null }) {
  return (
    <nav class="button-bar">
      {buttons.map((button) => {
        return (
          <span class={buttonClass(button, cursor)} data-action={button.action} title={button.hint}>
            {button.icon && <Icon icon={ICON_DRAWINGS[button.icon]} />}
            {button.face && (
              <span class="button-face">
                <Icon icon={ICON_DRAWINGS[button.face.icon]} />
                {button.face.text}
              </span>
            )}
            <span class="button-word">{button.title}</span>
          </span>
        );
      })}
    </nav>
  );
}
