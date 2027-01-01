// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
// Puts a description on the page: each region it gives replaces the one shown, a region it leaves out stays, the
// page's cursor or the sidebar's cursors given alone move on the region shown, and the toolkit draws again only a
// region whose description is another than before, changing only what differs in it; the drag under way, which each
// description gives whole, drawn on the sidebar, the page and the pointer's label; the page's glass and a dragged
// block at the size of type the top bar says, set on them alone, so that a change of it styles nothing off them; the
// system's Edit items Rust takes go to the page's listener; the window has the color the top bar says, and a dialog the
// other; and the box turns on or off, and what stands in front scrolls, as the description says.
import { render } from 'preact';
import { memo } from 'preact/compat';
import {
  GlassColorValues,
  KeyRegionValues,
  type UiDragDescription,
  type UiPageCursor,
  type UiPageDescription,
  type UiSidebarCursor,
  type UiSidebarDescription,
  type UiWindowDescription,
} from './generated/descriptions';
import { GLASS_STACK, WINDOW_GLASS } from './classNames';
import { takeInputs } from './input';
import { forgetLights } from './lights';
import { power } from './shell/Boot';
import { ContextBar } from './shell/ContextBar';
import { DragBlock } from './shell/DragBlock';
import { colorOver, frontColor } from './shell/glassColor';
import { MessageBox } from './shell/MessageBox';
import { PageFrame } from './shell/PageFrame';
import { Sidebar } from './shell/Sidebar';
import { Dropdown } from './shell/Subwindow';
import { TopBar } from './shell/TopBar';
import { DECLARED_TYPE_SIZE, typeSizeStyle } from './shell/typeSize';
import { withUnchangedParts } from './unchangedParts';
import { drawCanvases } from './widgets/partCanvases';
import { scrollFront } from './widgets/scrolling';

type Regions = Pick<
  UiWindowDescription,
  'top_bar' | 'sidebar' | 'context_bar' | 'page' | 'legend' | 'subwindow' | 'status' | 'clip_pictures' | 'part_pictures'
>;

const shown: Regions = {
  top_bar: null,
  sidebar: null,
  context_bar: null,
  page: null,
  legend: null,
  subwindow: null,
  status: null,
  clip_pictures: {},
  part_pictures: {},
};
/** The page last shown in each look, whose parts the next in that look that are the same go on being. */
const lastInLook = new Map<UiPageDescription['look'], UiPageDescription>();
/** The drag under way, which every description gives whole, the very one shown before where a step changed nothing. */
let shownDrag: UiDragDescription | null = null;

/** The regions, each drawn again only where a description it is given is another than before: a region Rust left out
 * is the very one shown before. */
const ShownTopBar = memo(TopBar);
const ShownSidebar = memo(Sidebar);
const ShownContextBar = memo(ContextBar);
const ShownPageFrame = memo(PageFrame);
const ShownDropdown = memo(Dropdown);

/** The color that the paint roller has chosen, green until the top bar is described. */
const windowColor = (regions: Regions) => regions.top_bar?.glass_color ?? GlassColorValues.Green;

/** One glass: two bars at its top, each as wide as it, and under them the page beside the open sidebar, which takes its
 * room from the page alone. */
function Window({ regions, drag }: { regions: Regions; drag: UiDragDescription | null }) {
  const typeSize = regions.top_bar?.type_size_percent ?? DECLARED_TYPE_SIZE;
  const glassColor = windowColor(regions);
  return (
    <>
      <div class={WINDOW_GLASS}>
        <ShownTopBar bar={regions.top_bar} />
        <ShownContextBar bar={regions.context_bar} />
        <div class="middle">
          <ShownSidebar sidebar={regions.sidebar} drag={drag} />
          <main class={GLASS_STACK} style={typeSizeStyle(typeSize)} data-keys={KeyRegionValues.Page}>
            <ShownPageFrame
              visit={regions.context_bar?.visit}
              page={regions.page}
              pictures={regions.clip_pictures}
              partPictures={regions.part_pictures}
              legend={regions.legend}
              subwindow={regions.subwindow}
              glassColor={glassColor}
              drag={drag}
            />
            <MessageBox status={regions.status} color={colorOver(frontColor(regions.subwindow, glassColor))} />
          </main>
        </div>
      </div>
      <ShownDropdown subwindow={regions.subwindow} glassColor={glassColor} />
      <DragBlock drag={drag} typeSize={typeSize} glassColor={frontColor(regions.subwindow, glassColor)} />
    </>
  );
}

/** The page's element the window is drawn in (index.html). */
export const WINDOW_ID = 'window';

/** The page shown with its cursor where a description that gives the cursor alone puts it, every other part of it the
 * very one shown before, so that only what the cursor touches is drawn again. */
function withCursor(page: UiPageDescription | null, cursor: UiPageCursor | null): UiPageDescription | null {
  return page && cursor ? { ...page, cursor: cursor.target } : page;
}

/** The sidebar shown with its cursor and its foot's buttons where a description that gives them alone puts them,
 * its list's rows and every other part the very ones shown before. */
function withSidebarCursor(
  sidebar: UiSidebarDescription | null,
  cursor: UiSidebarCursor | null,
): UiSidebarDescription | null {
  if (!sidebar || !cursor) {
    return sidebar;
  }
  const list = { ...sidebar.list, cursor: cursor.cursor, chosen: cursor.chosen };
  const { keys_in, buttons, foot_cursor } = cursor;
  return { ...sidebar, keys_in, buttons, foot_cursor, list };
}

/** A page's description of the parts shown the last time in its look that are the same. */
function withPartsShown(page: UiPageDescription | null): UiPageDescription | null {
  return page && withUnchangedParts(lastInLook.get(page.look), page);
}

/** The pictures of the patterns, or of an instrument's parts, with those a description brings, new or changed, in their
 * places; the very ones shown before where it brings none. */
function withPictures<Picture>(
  pictures: Record<string, Picture>,
  brought: Record<string, Picture>,
): Record<string, Picture> {
  return Object.keys(brought).length === 0 ? pictures : { ...pictures, ...brought };
}

/** Forgets the pictures that descriptions brought before, in place of which the whole window brings each one shown. */
export function forgetPictures(): void {
  shown.clip_pictures = {};
  shown.part_pictures = {};
}

export function apply(description: UiWindowDescription): void {
  shown.top_bar = description.top_bar ?? shown.top_bar;
  shown.sidebar = description.sidebar ?? withSidebarCursor(shown.sidebar, description.sidebar_cursor);
  shown.context_bar = description.context_bar ?? shown.context_bar;
  shown.page = withPartsShown(description.page) ?? withCursor(shown.page, description.page_cursor);
  if (shown.page) {
    lastInLook.set(shown.page.look, shown.page);
  }
  shown.clip_pictures = withPictures(shown.clip_pictures, description.clip_pictures);
  shown.part_pictures = withPictures(shown.part_pictures, description.part_pictures);
  shown.legend = description.legend ?? shown.legend;
  shown.subwindow = description.subwindow
    ? withUnchangedParts(shown.subwindow, description.subwindow)
    : shown.subwindow;
  shown.status = description.status ?? shown.status;
  shownDrag = withUnchangedParts(shownDrag, description.drag ?? null);
  const glassColor = windowColor(shown);
  const isOtherGlass = document.documentElement.dataset.glass !== glassColor;
  document.documentElement.dataset.glass = glassColor;
  const { system_items_taken: systemItems, chord_keys: chordKeys } = description;
  takeInputs({ systemItems, chordKeys, subwindow: shown.subwindow });
  const hasNewParts = Object.keys(description.part_pictures).length > 0;
  if (hasNewParts || (description.top_bar ?? description.sidebar ?? description.page ?? description.subwindow)) {
    forgetLights();
  }
  draw();
  if (isOtherGlass) {
    drawCanvases();
  }
  if (description.scroll) {
    scrollFront(description.scroll);
  }
  power(description.boot, shown.top_bar?.is_off ?? false);
}

/** The regions shown drawn into the window. */
function draw(): void {
  const root = document.getElementById(WINDOW_ID);
  if (root) {
    render(<Window regions={{ ...shown }} drag={shownDrag} />, root);
  }
}

/** The regions shown drawn again from nothing, each text measured again, as when the glass's type has loaded. */
export function drawAgain(): void {
  const root = document.getElementById(WINDOW_ID);
  if (root) {
    render(null, root);
  }
  forgetLights();
  draw();
}
