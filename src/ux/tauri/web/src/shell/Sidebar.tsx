// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
// The sidebar, always beside the page, laid out alike in every mode (answer 1121): its modes as icons in two rows of
// four, each named with its key under the pointer, the chosen one inverted; the chosen mode's name as its heading;
// the box its list is filtered by, always there, whose text is the page's until it is sent; the list on a pane of
// glass, scrolling inside it, its row that adds one last; and at its foot the group's dropdown where the mode has
// groups, then the mode's buttons.
import type { SidebarDescription, SidebarMode } from '../generated/descriptions';
import { Icon, MODE_ICONS } from '../icons';
import { ButtonBar } from '../widgets/ButtonBar';
import { GlassTable } from '../widgets/GlassTable';
import { SCROLL_AREA, useCursorInView } from '../widgets/scrolling';

/** What a mode's button says under the pointer: its name, and its key as the tracker's main screen shows it. */
function modeHint(mode: SidebarMode): string {
  return `${mode.title} (${mode.letter})`;
}

export function Sidebar({ sidebar }: { sidebar: SidebarDescription | null }) {
  const area = useCursorInView(sidebar?.list.cursor ?? null);
  return (
    <aside class="sidebar">
      {sidebar && (
        <>
          <nav class="modes">
            {sidebar.modes.map((mode) => (
              <span class={mode.is_chosen ? 'mode chosen' : 'mode'} data-target={mode.target} title={modeHint(mode)}>
                {mode.title in MODE_ICONS ? <Icon icon={MODE_ICONS[mode.title]} /> : mode.letter}
              </span>
            ))}
          </nav>
          <div class="sidebar-heading">{sidebar.modes.find((mode) => mode.is_chosen)?.title}</div>
          <input class="filter" type="text" spellcheck={false} data-target={sidebar.filter} />
          <div class={`${SCROLL_AREA} sidebar-list`} ref={area}>
            <GlassTable list={sidebar.list} cursor={sidebar.list.cursor} />
          </div>
          <div class="sidebar-foot">
            {sidebar.group && (
              <span class="group" data-target={sidebar.group.target} title={sidebar.group.hint}>
                {sidebar.group.title}
                <span class="picker-mark" />
              </span>
            )}
            <ButtonBar buttons={sidebar.buttons} />
          </div>
        </>
      )}
    </aside>
  );
}
