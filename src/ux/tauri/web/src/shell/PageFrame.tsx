// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
// The page region: the breadcrumbs where the page has any, the stripe in the page's color with its caption, and the
// glass. A details page's glass slides in over Arrange's when it opens and away when it closes; the slide never holds
// back an input, since every input goes to Rust as it comes and the glass that leaves takes no pointer.
import { useRef, useState } from 'preact/hooks';
import type { DetailsDescription, PageDescription } from '../generated/descriptions';
import { Details } from '../looks/Details';

export function PageFrame({ page, breadcrumbs }: { page: PageDescription | null; breadcrumbs: string[] }) {
  const details = page?.look === 'Details' ? page : null;
  const before = useRef<DetailsDescription | null>(null);
  const leaving = useRef<DetailsDescription | null>(null);
  const [, settle] = useState(0);
  if (details) leaving.current = null;
  else if (before.current) leaving.current = before.current;
  before.current = details;
  const left = () => {
    leaving.current = null;
    settle((count) => count + 1);
  };
  return (
    <main class="page-frame">
      {breadcrumbs.length > 0 && (
        <nav class="breadcrumbs">
          {breadcrumbs.map((crumb) => (
            <span class="crumb">{crumb}</span>
          ))}
        </nav>
      )}
      <div class="stripe" data-page-color={details?.stripe.color}>
        {details?.stripe.caption}
      </div>
      <div class="glass-stack">
        <div class="glass" />
        {details && (
          <div class="glass arriving" key="details">
            <Details details={details} />
          </div>
        )}
        {leaving.current && (
          <div class="glass leaving" onAnimationEnd={left}>
            <Details details={leaving.current} />
          </div>
        )}
      </div>
    </main>
  );
}
