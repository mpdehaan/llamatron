// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
// A row of tabs drawn on the glass itself: the chosen one inverted, the others outlined, a gap before each group, each
// with its icon, where it has one, before its name, and the toggle of a tab that switches something on.
import type { TabLabel, TargetId } from '../generated/descriptions';
import { Icon, TAB_ICONS } from '../icons';
import { Toggle } from './Toggle';

function tabClass(tab: TabLabel, cursor: TargetId | null): string {
  const marks = { chosen: tab.is_chosen, 'group-start': tab.is_group_start, cursor: tab.target === cursor };
  return ['tab', ...Object.entries(marks).flatMap(([mark, isMarked]) => (isMarked ? [mark] : []))].join(' ');
}

export function GlassTabs({ labels, kind, cursor }: { labels: TabLabel[]; kind: 'sides' | 'tabs'; cursor: TargetId | null }) {
  return (
    <nav class={kind}>
      {labels.map((tab) => {
        const icon = TAB_ICONS[tab.title];
        return (
          <span class={tabClass(tab, cursor)} data-target={tab.target}>
            {icon && <Icon icon={icon} />}
            <span class="tab-title">{tab.title}</span>
            {tab.is_on !== null && <Toggle isOn={tab.is_on} />}
          </span>
        );
      })}
    </nav>
  );
}
