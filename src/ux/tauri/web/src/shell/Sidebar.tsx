// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
// The sidebar, at the left of the page on every page: a tag for each of its modes, one under another at the glass's left
// edge, pointing right, named with its key under the pointer, in reverse video while its list is open, with the cursor's
// outline while the keys' cursor is on it; and at the right of the tags, while a list is open, that list, laid out alike
// in every mode: its mode's name; the box it is filtered by, which has the caret while the keys are on it, its text the
// page's until it is sent; the list, scrolling, its scroll mark at its right edge only where it is longer than its room,
// the mode's picture printed behind it at its lower right; and at its foot the mode's buttons, drawn by their words as
// every button on the glass is. While no list is open the page has the list's room.
// The sidebar is marked with the region of it the keys are in.
import type { RefObject } from 'preact';
import { useEffect, useRef } from 'preact/hooks';
import { CURSOR, FILTER, SIDEBAR_HEADING, SIDEBAR_LIST, SIDEBAR_TAG } from '../classNames';
import {
  KeyRegionValues,
  type UiDragDescription,
  type UiSidebarDescription,
  type UiSidebarMode,
} from '../generated/descriptions';
import { Icon, ICON_DRAWINGS } from '../icons';
import { SidebarArtwork } from '../widgets/Artwork';
import { ButtonBar } from '../widgets/ButtonBar';
import { GlassTable } from '../widgets/GlassTable';
import { ScrollFrame } from '../widgets/ScrollFrame';

/** The box a tag's shape is drawn in, and the shape: a rectangle whose right end is a point, its outline inside the
 * box. */
const TAG_BOX = '0 0 38 32';
const TAG_SHAPE = 'M1 1H26L37 16L26 31H1Z';

/** A tag's classes: chosen while its list is open, under the cursor where the keys are on the tags and the cursor on
 * it. */
function tagClass(isChosen: boolean, isUnderCursor: boolean): string {
  return [SIDEBAR_TAG, isChosen && 'chosen', isUnderCursor && CURSOR].filter(Boolean).join(' ');
}

/** The tags, one for each mode. */
function Tags({ sidebar }: { sidebar: UiSidebarDescription }) {
  const cursor = sidebar.keys_in === KeyRegionValues.Modes ? sidebar.mode_cursor : null;
  return (
    <nav class="sidebar-tags" data-keys={KeyRegionValues.Modes}>
      {sidebar.modes.map((mode, at) => (
        <span class={tagClass(mode.is_chosen, at === cursor)} data-target={mode.target} title={mode.hint} key={mode.id}>
          <svg class="tag-shape" viewBox={TAG_BOX}>
            <path d={TAG_SHAPE} />
          </svg>
          <Icon icon={ICON_DRAWINGS[mode.icon]} />
        </span>
      ))}
    </nav>
  );
}

/** The filter box has the caret exactly while Rust has the keys on it. */
function useCaretWhileKeysIn(box: RefObject<HTMLInputElement | null>, isIn: boolean): void {
  useEffect(() => {
    if (isIn) {
      box.current?.focus();
    } else if (document.activeElement === box.current) {
      box.current?.blur();
    }
  }, [isIn]);
}

type OpenList = { sidebar: UiSidebarDescription; mode: UiSidebarMode; drag: UiDragDescription | null };

/** The open list of a mode. */
function ModeList({ sidebar, mode, drag }: OpenList) {
  const box = useRef<HTMLInputElement>(null);
  useCaretWhileKeysIn(box, sidebar.keys_in === KeyRegionValues.Filter);
  return (
    <div class="sidebar-open">
      <div class={SIDEBAR_HEADING}>{mode.title}</div>
      <input
        class={FILTER}
        type="text"
        spellcheck={false}
        placeholder={sidebar.filter_placeholder}
        maxLength={sidebar.filter_longest}
        data-target={sidebar.filter}
        data-keys={KeyRegionValues.Filter}
        ref={box}
      />
      <ScrollFrame
        frame={{ class: SIDEBAR_LIST }}
        behind={<SidebarArtwork picture={mode.artwork} />}
        cursor={sidebar.list.cursor}
      >
        <GlassTable list={sidebar.list} cursor={sidebar.list.cursor} drag={drag} />
      </ScrollFrame>
      <div class="sidebar-foot">
        <ButtonBar buttons={sidebar.buttons} cursor={sidebar.foot_cursor} />
      </div>
    </div>
  );
}

export function Sidebar({ sidebar, drag }: { sidebar: UiSidebarDescription | null; drag: UiDragDescription | null }) {
  const chosen = sidebar?.modes.find((mode) => mode.is_chosen);
  return (
    <aside class="sidebar" data-keys={KeyRegionValues.List} data-keys-in={sidebar?.keys_in ?? undefined}>
      {sidebar && <Tags sidebar={sidebar} />}
      {sidebar && chosen && <ModeList sidebar={sidebar} mode={chosen} drag={drag} />}
    </aside>
  );
}
