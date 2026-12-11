// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
// The bar across the foot, for the events that matter; a refusal is lit, with its mark, until the next input.
import type { InfoBarDescription } from '../generated/descriptions';
import { ICONS, Icon } from '../icons';

export function InfoBar({ bar }: { bar: InfoBarDescription | null }) {
  const isRefusal = bar?.is_refusal ?? false;
  return (
    <footer class={isRefusal ? 'info-bar refusal' : 'info-bar'}>
      {isRefusal && <Icon icon={ICONS.refusal} />}
      {bar?.text}
    </footer>
  );
}
