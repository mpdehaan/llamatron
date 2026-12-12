// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
// The sidebar, always beside the page, laid out alike in every mode (answer 1121): its modes as icons in two rows of
// four, each named with its key under the pointer, the chosen one inverted, the one under the icons' cursor ringed in
// the cursor's color while Shift+Tab has the keys on them, and after them, alike, the buttons that
// stand among them (the Song wizard's); the chosen mode's name as its heading; the box its list is filtered by,
// always there with the same left edge, height and row, whose text is the page's until it is sent, taking its row's
// width but where the group's dropdown stands beside it, in a mode with groups, the group filtering the list as the
// text does; the list on a pane of glass, scrolling inside it; and at its foot the mode's buttons, large,
// two a row, each its icon and its word.
// A mode's icon is found by its name and its words under the pointer come from Rust.
import type { SidebarDescription } from '../generated/descriptions';
import { ACTION_ICONS, Icon, MODE_ICONS } from '../icons';
import { ButtonBar } from '../widgets/ButtonBar';
import { GlassTable } from '../widgets/GlassTable';
import { SCROLL_AREA, useCursorInView } from '../widgets/scrolling';

/** A mode icon's classes: chosen where its mode is shown, under the cursor where the keys are on the icons and the
 * cursor on it (counted over the modes, then the buttons). */
function iconClass(at: number, cursor: number | null, isChosen: boolean): string {
  return ['mode', isChosen && 'chosen', at === cursor && 'cursor'].filter(Boolean).join(' ');
}

export function Sidebar({ sidebar }: { sidebar: SidebarDescription | null }) {
  const area = useCursorInView(sidebar?.list.cursor ?? null);
  return (
    <aside class="sidebar" data-keys="Sidebar">
      {sidebar && (
        <>
          <nav class="modes" data-keys="Modes">
            {sidebar.modes.map((mode, at) => (
              <span class={iconClass(at, sidebar.mode_cursor, mode.is_chosen)} data-target={mode.target} title={mode.hint}>
                <Icon icon={MODE_ICONS[mode.id]} />
              </span>
            ))}
            {sidebar.mode_buttons.map((button, at) => (
              <span class={iconClass(sidebar.modes.length + at, sidebar.mode_cursor, false)} data-action={button.action} title={button.hint}>
                {ACTION_ICONS[button.action] ? <Icon icon={ACTION_ICONS[button.action]!} /> : button.title}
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
