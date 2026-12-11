// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
// The page region: the breadcrumbs' row, empty on Arrange, so that nothing under it moves from page to page; the
// stripe in the page's color with its caption, and the glass. Arrange's glass, or a list's, lies under every details
// page; a details page's glass slides in over it when it opens and away when it closes; the slide never holds back an
// input, since every input goes to Rust as it comes and the glass that leaves takes no pointer. A subwindow stands
// over them all.
import { useRef, useState } from 'preact/hooks';
import type { DetailsDescription, PageDescription, SubwindowDescription } from '../generated/descriptions';
import { Details } from '../looks/Details';
import { Look } from '../looks/Look';
import { Subwindow } from './Subwindow';

type Frame = { page: PageDescription | null; breadcrumbs: string[]; subwindow: SubwindowDescription | null };

export function PageFrame({ page, breadcrumbs, subwindow }: Frame) {
  const details = page?.look === 'Details' ? page : null;
  const under = useRef<PageDescription | null>(null);
  const before = useRef<DetailsDescription | null>(null);
  const leaving = useRef<DetailsDescription | null>(null);
  const [, settle] = useState(0);
  if (page && !details) under.current = page;
  if (details) leaving.current = null;
  else if (before.current) leaving.current = before.current;
  before.current = details;
  const left = () => {
    leaving.current = null;
    settle((count) => count + 1);
  };
  return (
    <main class="page-frame">
      <nav class="breadcrumbs">
        {breadcrumbs.map((crumb) => (
          <span class="crumb">{crumb}</span>
        ))}
      </nav>
      <div class="stripe" data-page-color={details?.stripe.color}>
        {details?.stripe.caption}
      </div>
      <div class="glass-stack">
        <div class="glass">{under.current && <Look page={under.current} />}</div>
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
        <Subwindow subwindow={subwindow} />
      </div>
    </main>
  );
}
