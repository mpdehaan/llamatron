// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
// A row of tabs drawn on the glass itself: the chosen one inverted, the others outlined, a gap before each group, each
// with its icon, where it has one, before its name, and the toggle of a tab that switches something on. Tabs that do
// not fit the glass never wrap: the row shows the run of whole tabs that fits, as a column group shows its columns,
// each other tab hidden whole, never cut at either end, the tab under the cursor or else the chosen one kept in the run,
// with a mark on the line under the row at each end that has more tabs past it, the row's word for more with the
// forward icon after it at the right and the backward icon before it at the left, in the glass's ink, a click on it
// showing the next tab that way (answers 1112, 2714, 3303 A).
import type { UiTabLabel, UiTabRow, UiTargetId } from '../generated/descriptions';
import { Icon, ICONS, ICON_DRAWINGS } from '../icons';
import { TAB_ROW, useFittedRow } from './scrolling';
import { Toggle } from './Toggle';

/** The one blank cell between a mark's word and its icon. */
const CELL_GAP = ' ';

function tabClass(tab: UiTabLabel, cursor: UiTargetId | null): string {
  const marks = { chosen: tab.is_chosen, 'group-start': tab.is_group_start, cursor: tab.target === cursor };
  return ['tab', ...Object.entries(marks).flatMap(([mark, isMarked]) => (isMarked ? [mark] : []))].join(' ');
}

export function GlassTabs({
  tabs,
  kind,
  cursor,
}: {
  tabs: UiTabRow;
  kind: 'sides' | 'tabs';
  cursor: UiTargetId | null;
}) {
  const labels = tabs.labels;
  const underCursor = labels.findIndex((tab) => tab.target === cursor);
  const shown = underCursor >= 0 ? underCursor : labels.findIndex((tab) => tab.is_chosen);
  const row = useFittedRow<HTMLElement>(() => shown, tabs);
  return (
    <div class={`${TAB_ROW} ${kind}-row`}>
      <span class="chevron before" data-scroll-run="-1">
        <Icon icon={ICONS.moreBefore} />
        {`${CELL_GAP}${tabs.more}`}
      </span>
      <nav class={kind} ref={row}>
        {labels.map((tab) => {
          return (
            <span class={tabClass(tab, cursor)} data-target={tab.target}>
              {tab.icon && <Icon icon={ICON_DRAWINGS[tab.icon]} />}
              <span class="tab-title">{tab.title}</span>
              {tab.is_on !== null && <Toggle isOn={tab.is_on} />}
            </span>
          );
        })}
      </nav>
      <span class="chevron after" data-scroll-run="1">
        {`${tabs.more}${CELL_GAP}`}
        <Icon icon={ICONS.moreAfter} />
      </span>
    </div>
  );
}
