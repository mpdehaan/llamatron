// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
// A row of buttons that each choose what a part of the page shows, as those under a pattern's notes, each opening or
// closing the box of some of the notes' settings: its icon and its name, dark while what it chooses is shown, lit where
// a closed box has settings, outlined where the keys' cursor is on it.
import { CURSOR } from '../classNames';
import type { UiBoxButton, UiTargetId } from '../generated/descriptions';
import { ICON_DRAWINGS, Icon } from '../icons';

/** The class of the row of these buttons. */
export const BOX_BUTTONS = 'box-buttons';

function buttonClass(button: UiBoxButton, cursor: UiTargetId | null): string {
  const marks = {
    open: button.is_open,
    lit: button.has_settings && !button.is_open,
    [CURSOR]: button.target === cursor,
  };
  return ['bar-button', ...Object.entries(marks).flatMap(([mark, isMarked]) => (isMarked ? [mark] : []))].join(' ');
}

export function BoxButtons({ buttons, cursor }: { buttons: UiBoxButton[]; cursor: UiTargetId | null }) {
  return (
    <nav class={`button-bar ${BOX_BUTTONS}`}>
      {buttons.map((button) => (
        <span class={buttonClass(button, cursor)} data-target={button.target}>
          {button.icon && <Icon icon={ICON_DRAWINGS[button.icon]} />}
          <span class="button-word">{button.label}</span>
        </span>
      ))}
    </nav>
  );
}
