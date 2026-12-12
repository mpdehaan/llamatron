// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
// The sidebar, always beside the page, laid out alike in every mode (answer 1121): its modes as icons in two rows of
// four, each named with its key under the pointer, the chosen one inverted; the chosen mode's name as its heading;
// the box its list is filtered by, always there and always the same size in the same place, whose text is the page's
// until it is sent, and beside it on its row the group's dropdown where the mode has groups, the group filtering the
// list as the text does; the list on a pane of glass, scrolling inside it; and at its foot the mode's buttons, large,
// two a row, each its icon and its word.
// A mode's icon is found by its name and its words under the pointer come from Rust.
import type { SidebarDescription } from '../generated/descriptions';
import { Icon, MODE_ICONS } from '../icons';
import { ButtonBar } from '../widgets/ButtonBar';
import { GlassTable } from '../widgets/GlassTable';
import { SCROLL_AREA, useCursorInView } from '../widgets/scrolling';

export function Sidebar({ sidebar }: { sidebar: SidebarDescription | null }) {
  const area = useCursorInView(sidebar?.list.cursor ?? null);
  return (
    <aside class="sidebar" data-keys="Sidebar">
      {sidebar && (
        <>
          <nav class="modes">
            {sidebar.modes.map((mode) => (
              <span class={mode.is_chosen ? 'mode chosen' : 'mode'} data-target={mode.target} title={mode.hint}>
                <Icon icon={MODE_ICONS[mode.id]} />
              </span>
            ))}
          </nav>
          <div class="sidebar-heading">{sidebar.modes.find((mode) => mode.is_chosen)?.title}</div>
          <div class="filter-row">
            <input class="filter" type="text" spellcheck={false} data-target={sidebar.filter} />
            {sidebar.group && (
              <span class="group" data-target={sidebar.group.target} title={sidebar.group.hint}>
                <span class="group-name">{sidebar.group.title}</span>
                <span class="picker-mark" />
              </span>
            )}
          </div>
          <div class={`${SCROLL_AREA} sidebar-list`} ref={area}>
            <GlassTable list={sidebar.list} cursor={sidebar.list.cursor} />
          </div>
          <div class="sidebar-foot">
            <ButtonBar buttons={sidebar.buttons} />
          </div>
        </>
      )}
    </aside>
  );
}
