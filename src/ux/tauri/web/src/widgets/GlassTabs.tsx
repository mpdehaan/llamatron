// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
// Tabs drawn on the glass itself, in a row, or in a list one under another: the chosen one lit, a gap before each group,
// each with its icon, where it has one, before its name, and the toggle of a tab that switches something on. Tabs of a
// row that do not fit the glass never wrap: the row shows the run of whole tabs that fits, as a column group shows its
// columns, each other tab hidden whole, never cut at either end, the tab under the cursor or else the chosen one always
// in the run, with a chevron beside the row at each end that has tabs past it, a click on it showing the next tab that
// way.
import { CURSOR } from '../classNames';
import { type UiTabLabel, type UiTabRow, UiTabDirectionValues, type UiTargetId } from '../generated/descriptions';
import { Icon, ICON_DRAWINGS } from '../icons';
import { Chevron } from './Chevron';
import { TAB_ROW, useFittedRow } from './scrolling';
import { Toggle } from './Toggle';

function tabClass(tab: UiTabLabel, cursor: UiTargetId | null): string {
  const marks = { chosen: tab.is_chosen, 'group-start': tab.is_group_start, [CURSOR]: tab.target === cursor };
  return ['tab', ...Object.entries(marks).flatMap(([mark, isMarked]) => (isMarked ? [mark] : []))].join(' ');
}

/** The tabs in order, each with its icon, its name and its toggle, where it has them. */
function Tabs({ labels, cursor }: { labels: UiTabLabel[]; cursor: UiTargetId | null }) {
  return (
    <>
      {labels.map((tab) => (
        <span class={tabClass(tab, cursor)} data-target={tab.target}>
          {tab.icon && <Icon icon={ICON_DRAWINGS[tab.icon]} />}
          <span class="tab-title">{tab.title}</span>
          {tab.is_on !== null && <Toggle isOn={tab.is_on} />}
        </span>
      ))}
    </>
  );
}

/** A page's or a dialog's tabs, in the direction the description gives. */
export function GlassTabs(shown: { tabs: UiTabRow; cursor: UiTargetId | null }) {
  switch (shown.tabs.direction) {
    case UiTabDirectionValues.Across:
      return <TabsAcross {...shown} />;
    case UiTabDirectionValues.Down:
      return (
        <nav class="tabs tab-list">
          <Tabs labels={shown.tabs.labels} cursor={shown.cursor} />
        </nav>
      );
  }
}

/** A row of tabs, which shows the run of whole ones that fits. */
function TabsAcross({ tabs, cursor }: { tabs: UiTabRow; cursor: UiTargetId | null }) {
  const labels = tabs.labels;
  const underCursor = labels.findIndex((tab) => tab.target === cursor);
  const shown = underCursor >= 0 ? underCursor : labels.findIndex((tab) => tab.is_chosen);
  const row = useFittedRow<HTMLElement>(() => shown, tabs);
  return (
    <div class={`${TAB_ROW} tabs-row`}>
      <Chevron end="before" />
      <nav class="tabs" ref={row}>
        <Tabs labels={labels} cursor={cursor} />
      </nav>
      <Chevron end="after" />
    </div>
  );
}
