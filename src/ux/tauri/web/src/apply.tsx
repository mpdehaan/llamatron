// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
// Puts a description on the page: each region it gives replaces the one shown, a region it leaves out stays, and the
// toolkit changes only what differs; the system's Edit items Rust takes go to the page's listener; and the box turns on
// or off as the description says.
import { render } from 'preact';
import type { UiPageColor, UiWindowDescription } from './generated/descriptions';
import { takeSystemItems } from './input';
import { InfoBar } from './shell/InfoBar';
import { power } from './shell/Boot';
import { PageFrame } from './shell/PageFrame';
import { Sidebar } from './shell/Sidebar';
import { Dropdown } from './shell/Subwindow';
import { TopBar } from './shell/TopBar';

type Regions = Pick<UiWindowDescription, 'top_bar' | 'sidebar' | 'page' | 'subwindow' | 'info_bar' | 'legend'>;

const shown: Regions = { top_bar: null, sidebar: null, page: null, subwindow: null, info_bar: null, legend: null };

/** The stripe's color on Arrange's own grid, under every page. */
const HOME: UiPageColor = 'Home';

function Window({ regions }: { regions: Regions }) {
  return (
    <>
      <TopBar bar={regions.top_bar} color={regions.page?.look === 'Details' ? regions.page.stripe.color : HOME} />
      <div class="middle">
        <Sidebar sidebar={regions.sidebar} />
        <PageFrame
          page={regions.page}
          isOverArrange={regions.top_bar?.is_over_arrange ?? false}
          home={regions.top_bar?.home ?? null}
          subwindow={regions.subwindow}
          legend={regions.legend}
        />
      </div>
      <InfoBar bar={regions.info_bar} />
      <Dropdown subwindow={regions.subwindow} />
    </>
  );
}

export function apply(description: UiWindowDescription): void {
  shown.top_bar = description.top_bar ?? shown.top_bar;
  shown.sidebar = description.sidebar ?? shown.sidebar;
  shown.page = description.page ?? shown.page;
  shown.subwindow = description.subwindow ?? shown.subwindow;
  shown.info_bar = description.info_bar ?? shown.info_bar;
  shown.legend = description.legend ?? shown.legend;
  takeSystemItems(description.system_items_taken);
  render(<Window regions={{ ...shown }} />, document.getElementById('window')!);
  power(description.boot, shown.top_bar?.is_off ?? false);
}
