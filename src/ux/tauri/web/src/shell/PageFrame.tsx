// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
// The page region: the stripe in the page's color with its caption, where the page has one, over the glass.
import type { PageDescription } from '../generated/descriptions';

export function PageFrame({ page }: { page: PageDescription | null }) {
  const stripe = page?.look === 'Details' ? page.stripe : null;
  return (
    <main class="page-frame">
      <div class="stripe" data-page-color={stripe?.color}>
        {stripe?.caption}
      </div>
      <div class="glass" />
    </main>
  );
}
