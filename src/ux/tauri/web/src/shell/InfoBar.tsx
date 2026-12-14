// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
// The bar across the foot, on every page: a pane of glass for the events that matter, a refusal shown with its mark
// until the next input; and at its right the buttons that act on what the keys are on, such as Delete.
import type { UiInfoBarDescription } from '../generated/descriptions';
import { ICONS, Icon } from '../icons';
import { ButtonBar } from '../widgets/ButtonBar';

export function InfoBar({ bar }: { bar: UiInfoBarDescription | null }) {
  const isRefusal = bar?.is_refusal ?? false;
  return (
    <footer class={isRefusal ? 'info-bar refusal' : 'info-bar'}>
      <div class="info-lcd">
        {isRefusal && <Icon icon={ICONS.refusal} />}
        {bar?.text}
      </div>
      {bar && bar.buttons.length > 0 && (
        <div class="info-buttons">
          <ButtonBar buttons={bar.buttons} />
        </div>
      )}
    </footer>
  );
}
