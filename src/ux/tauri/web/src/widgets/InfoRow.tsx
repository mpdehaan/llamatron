// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
// The sentence that tells a person what a tab is for, the last row of the box at the top of the tab, or the only one: a
// boxed "i", then the text.
import { ICONS, Icon } from '../icons';

export function InfoRow({ text }: { text: string }) {
  return (
    <div class="info">
      <Icon icon={ICONS.info} />
      <span>{text}</span>
    </div>
  );
}
