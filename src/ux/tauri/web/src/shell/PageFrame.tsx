// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
// The page region: the back arrow's row, empty on Arrange, so that nothing under it moves from page to page, the arrow
// standing on every page over Arrange and going straight home to Arrange, saying so under the pointer; the stripe in
// the page's color, and the glass, whose caption names what is edited, its legend's lines set from the legend's
// description. Arrange's glass, or a list's, lies under every details page; a details page's glass slides in over it
// when it opens and away when it closes; the slide never holds back an input, since every input goes to Rust as it
// comes and the glass that leaves takes no pointer. The key legend stands at the glass's foot, in room every glass
// leaves for it, so that nothing moves as its keys change. A dialog stands boxed inside the glass over them all, the
// glass dimmed behind it.
import { useRef, useState } from 'preact/hooks';
import type {
  UiButtonDescription,
  UiDetailsDescription,
  UiKeyLegend,
  UiPageColor,
  UiPageDescription,
  UiSubwindowDescription,
} from '../generated/descriptions';
import { ICONS, Icon } from '../icons';
import { Details } from '../looks/Details';
import { Look } from '../looks/Look';
import { Legend } from '../widgets/Legend';
import { Subwindow } from './Subwindow';

/** The stripe's color on Arrange's own grid, under every page. */
const HOME: UiPageColor = 'Home';

type Frame = {
  page: UiPageDescription | null;
  isOverArrange: boolean;
  home: UiButtonDescription | null;
  subwindow: UiSubwindowDescription | null;
  legend: UiKeyLegend | null;
};

export function PageFrame({ page, isOverArrange, home, subwindow, legend }: Frame) {
  const details = page?.look === 'Details' ? page : null;
  const under = useRef<UiPageDescription | null>(null);
  const before = useRef<UiDetailsDescription | null>(null);
  const leaving = useRef<UiDetailsDescription | null>(null);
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
    <main class="page-frame" data-keys="Page">
      <nav class="back-row">
        {home && isOverArrange && (
          <span class="back" data-target={home.target} title={home.hint}>
            <Icon icon={ICONS.back} />
          </span>
        )}
      </nav>
      <div class="stripe" data-page-color={details?.stripe.color ?? HOME} />
      <div class="glass-stack" style={{ '--legend-lines': legend?.lines }}>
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
        <Legend legend={legend} />
        <Subwindow subwindow={subwindow} />
      </div>
    </main>
  );
}
