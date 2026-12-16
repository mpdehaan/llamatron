// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
// A row of tabs drawn on the glass itself: the chosen one inverted, the others outlined, a gap before each group, each
// with its icon, where it has one, before its name, and the toggle of a tab that switches something on. Tabs that do
// not fit the glass never wrap: the row scrolls sideways, the tab under the cursor or else the chosen one kept in view,
// with a mark on the line under the row at each end that has more tabs past it, the row's word for more with the
// forward icon after it at the right and the backward icon before it at the left, in the glass's ink, a click on it
// showing the next tab that way (answers 1112, 2714).
import { useLayoutEffect, useRef } from 'preact/hooks';
import type { UiTabLabel, UiTabRow, UiTargetId } from '../generated/descriptions';
import { Icon, ICONS, ICON_DRAWINGS } from '../icons';
import { SCROLL_AREA, TAB_ROW, keepInView, markTabEnds } from './scrolling';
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
  const row = useRef<HTMLElement>(null);
  const shown = labels.find((tab) => tab.target === cursor) ?? labels.find((tab) => tab.is_chosen);
  useLayoutEffect(() => {
    const strip = row.current;
    const tab = strip?.querySelector<HTMLElement>(`[data-target="${shown?.target}"]`);
    if (strip && tab) {
      keepInView(strip, tab);
    }
    if (strip) {
      markTabEnds(strip);
    }
  });
  return (
    <div class={`${TAB_ROW} ${kind}-row`}>
      <span class="chevron before" data-scroll-tabs="-1">
        <Icon icon={ICONS.moreBefore} />
        {`${CELL_GAP}${tabs.more}`}
      </span>
      <nav class={`${SCROLL_AREA} ${kind}`} ref={row}>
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
      <span class="chevron after" data-scroll-tabs="1">
        {`${tabs.more}${CELL_GAP}`}
        <Icon icon={ICONS.moreAfter} />
      </span>
    </div>
  );
}
