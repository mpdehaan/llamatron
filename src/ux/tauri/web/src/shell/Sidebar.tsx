// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
// The sidebar, always beside the page, laid out alike in every mode (answer 1121): its six modes as keys in one row,
// standing in the top bar directly above it (SidebarModes), each in the color of the pages it lists and named with its
// key under the pointer, the chosen one held down, the one under the icons' cursor ringed in the cursor's color while
// the keys are on them; then the chosen mode's name as its heading, after a circle in its color, on a strip of glass;
// under it one pane of glass,
// starting on the line the page's glass starts on, holding at its top the box its list is filtered by, an outlined
// field on the glass which has the caret while the keys are on it,
// always there with the same left edge, height and row, whose text is the page's until it is sent, taking its row's
// width; and under it the list, scrolling inside the pane, its scroll mark at its right edge standing only where
// it holds more than it shows (LCD.8), the chosen mode's picture printed behind it at its lower right (UX-96); and at
// the glass's foot the mode's buttons, drawn on the glass by their words as
// every button on the glass is, the one under the keys' cursor inverted while the keys are there. A row dragged from
// the list is marked as every drag's starting place is.
// A mode's icon is found by its name and its words under the pointer come from Rust; the sidebar is marked with the
// region of it the keys are in.
import type { RefObject } from 'preact';
import { useEffect, useRef } from 'preact/hooks';
import { CURSOR, FILTER, SIDEBAR_HEADING, SIDEBAR_LIST } from '../classNames';
import { KeyRegionValues, type UiDragDescription, type UiSidebarDescription } from '../generated/descriptions';
import { Icon, ICON_DRAWINGS } from '../icons';
import { SidebarArtwork } from '../widgets/Artwork';
import { ButtonBar } from '../widgets/ButtonBar';
import { GlassTable } from '../widgets/GlassTable';
import { ScrollMark } from '../widgets/ScrollBox';
import { SCROLL_AREA, SCROLL_FRAME, useCursorInView, useOverflowMark } from '../widgets/scrolling';
import { ColorDot } from './ColorDot';

/** A mode icon's classes: chosen where its mode is shown, under the cursor where the keys are on the icons and the
 * cursor on it. */
function iconClass(at: number, cursor: number | null, isChosen: boolean): string {
  return ['mode', isChosen && 'chosen', at === cursor && CURSOR].filter(Boolean).join(' ');
}

/** The sidebar's mode keys, in the top bar above the sidebar, the first keys the top bar's arrows reach. */
export function SidebarModes({ sidebar }: { sidebar: UiSidebarDescription | null }) {
  const iconCursor = sidebar?.keys_in === KeyRegionValues.Modes ? sidebar.mode_cursor : null;
  return (
    <nav class="modes" data-keys={KeyRegionValues.Modes}>
      {sidebar?.modes.map((mode, at) => (
        <span
          class={iconClass(at, iconCursor, mode.is_chosen)}
          data-target={mode.target}
          data-page-color={mode.color}
          title={mode.hint}
        >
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

/** The sidebar's heading: a circle in its mode's color (3394, the user), then the mode's name. */
function SidebarHeading({ sidebar }: { sidebar: UiSidebarDescription }) {
  const chosen = sidebar.modes.find((mode) => mode.is_chosen);
  return (
    <div class={SIDEBAR_HEADING}>
      {chosen && <ColorDot color={chosen.color} />}
      {chosen?.title}
    </div>
  );
}

export function Sidebar({ sidebar, drag }: { sidebar: UiSidebarDescription | null; drag: UiDragDescription | null }) {
  const area = useCursorInView(sidebar?.list.cursor ?? null);
  const frame = useOverflowMark();
  const box = useRef<HTMLInputElement>(null);
  const keysIn = sidebar?.keys_in ?? null;
  useCaretWhileKeysIn(box, keysIn === KeyRegionValues.Filter);
  const chosen = sidebar?.modes.find((mode) => mode.is_chosen);
  return (
    <aside class="sidebar" data-keys={KeyRegionValues.List} data-keys-in={keysIn ?? undefined}>
      {sidebar && (
        <>
          <SidebarHeading sidebar={sidebar} />
          <div class="sidebar-glass">
            <div class="filter-row">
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
            </div>
            <div class={`${SIDEBAR_LIST} ${SCROLL_FRAME}`} ref={frame}>
              {chosen && <SidebarArtwork picture={chosen.artwork} />}
              <div class={SCROLL_AREA} ref={area}>
                <GlassTable list={sidebar.list} cursor={sidebar.list.cursor} drag={drag} />
              </div>
              <ScrollMark />
            </div>
            <div class="sidebar-foot">
              <ButtonBar buttons={sidebar.buttons} cursor={sidebar.foot_cursor} />
            </div>
          </div>
        </>
      )}
    </aside>
  );
}
