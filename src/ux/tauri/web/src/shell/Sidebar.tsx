// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
// The sidebar, at the left of the page on every page while a list is open, the list laid out alike in every mode: its
// mode's name, and at the right end of its line the arrow that closes it; the box it is filtered by, which has the caret
// while the keys are on it, its text the page's until it is sent; the list, scrolling, its scroll mark at its right edge
// only where it is longer than its room, the mode's picture printed behind it at its lower right; and at its foot the
// mode's buttons, drawn by their words as every button on the glass is. While no list is open the page has the sidebar's
// room. The sidebar is marked with the region of it the keys are in.
import type { RefObject } from 'preact';
import { useEffect, useRef } from 'preact/hooks';
import { FILTER, SIDEBAR_HEADING, SIDEBAR_LIST } from '../classNames';
import {
  KeyRegionValues,
  type UiBarButton,
  type UiDragDescription,
  type UiSidebarDescription,
} from '../generated/descriptions';
import { ICON_DRAWINGS, Icon } from '../icons';
import { SidebarArtwork } from '../widgets/Artwork';
import { ButtonBar } from '../widgets/ButtonBar';
import { GlassTable } from '../widgets/GlassTable';
import { ScrollFrame } from '../widgets/ScrollFrame';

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

function CloseArrow({ button }: { button: UiBarButton }) {
  return (
    <span class="sidebar-close" data-action={button.action} title={button.hint}>
      {button.icon && <Icon icon={ICON_DRAWINGS[button.icon]} />}
    </span>
  );
}

/** The open sidebar, and the drag under way. */
type OpenSidebar = { sidebar: UiSidebarDescription; drag: UiDragDescription | null };

function OpenList({ sidebar, drag }: OpenSidebar) {
  const box = useRef<HTMLInputElement>(null);
  useCaretWhileKeysIn(box, sidebar.keys_in === KeyRegionValues.Filter);
  return (
    <aside class="sidebar" data-keys={KeyRegionValues.List} data-keys-in={sidebar.keys_in ?? undefined}>
      <div class={SIDEBAR_HEADING}>
        {sidebar.title}
        <CloseArrow button={sidebar.close_button} />
      </div>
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
        behind={<SidebarArtwork picture={sidebar.artwork} />}
        cursor={sidebar.list.cursor}
      >
        <GlassTable list={sidebar.list} cursor={sidebar.list.cursor} drag={drag} />
      </ScrollFrame>
      <div class="sidebar-foot">
        <ButtonBar buttons={sidebar.buttons} cursor={sidebar.foot_cursor} />
      </div>
    </aside>
  );
}

export function Sidebar({ sidebar, drag }: { sidebar: UiSidebarDescription | null; drag: UiDragDescription | null }) {
  return sidebar?.is_open ? <OpenList sidebar={sidebar} drag={drag} /> : null;
}
