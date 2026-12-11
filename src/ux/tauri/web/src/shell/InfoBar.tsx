// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
// The bar across the foot, on every page: a pane of glass for the events that matter, a refusal shown with its mark
// until the next input; and beside it the page's own buttons, after the name of the view the page is in where it has
// more than one.
import type { InfoBarDescription } from '../generated/descriptions';
import { ICONS, Icon } from '../icons';
import { ButtonBar } from '../widgets/ButtonBar';

export function InfoBar({ bar }: { bar: InfoBarDescription | null }) {
  const isRefusal = bar?.is_refusal ?? false;
  return (
    <footer class={isRefusal ? 'info-bar refusal' : 'info-bar'}>
      <div class="info-lcd">
        {isRefusal && <Icon icon={ICONS.refusal} />}
        {bar?.text}
      </div>
      {bar?.view && <span class="view-name">{bar.view}</span>}
      <ButtonBar buttons={bar?.buttons ?? []} />
    </footer>
  );
}
