// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
// The sidebar, always beside the page: its modes as icons, each named with its key under the pointer, the chosen one
// inverted; the chosen mode's name as its heading, so a person knows which mode it is in; under it, where the mode has
// groups, the dropdown that picks the list's group, showing the group's name; the list on a pane of glass, scrolling
// inside it; and the buttons at its foot.
import type { SidebarDescription, SidebarMode } from '../generated/descriptions';
import { Icon, MODE_ICONS } from '../icons';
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
          {sidebar.group && (
            <span class="group" data-target={sidebar.group.target}>
              {sidebar.group.title}
              <span class="picker-mark" />
            </span>
          )}
          <div class={`${SCROLL_AREA} sidebar-list`} ref={area}>
            <GlassTable list={sidebar.list} cursor={sidebar.list.cursor} />
          </div>
          <div class="sidebar-buttons">
            {sidebar.buttons.map((button) => (
              <span class="button" data-target={button.target}>
                {button.title}
              </span>
            ))}
          </div>
        </>
      )}
    </aside>
  );
}
