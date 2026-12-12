// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
// A bar of buttons, each an action: its icon, where it has one, and its title beside it; what it does and its key
// under the pointer; greyed where it does not apply, lit where it is on already; a gap before each group. A press sends the
// action; whether it does anything is Rust's to say.
import type { BarButton } from '../generated/descriptions';
import { ACTION_ICONS, Icon } from '../icons';

function buttonClass(button: BarButton): string {
  const marks = { greyed: button.standing === 'Greyed', lit: button.standing === 'Lit', 'group-start': button.starts_group };
  return ['bar-button', ...Object.entries(marks).flatMap(([mark, isMarked]) => (isMarked ? [mark] : []))].join(' ');
}

export function ButtonBar({ buttons }: { buttons: BarButton[] }) {
  return (
    <nav class="button-bar">
      {buttons.map((button) => {
        const icon = ACTION_ICONS[button.action];
        return (
          <span class={buttonClass(button)} data-action={button.action} title={button.hint}>
            {icon && <Icon icon={icon} />}
            <span class="button-word">{button.title}</span>
          </span>
        );
      })}
    </nav>
  );
}
