// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
// The panel under a page's tiles: at its top the name of the part shown, what it is, the names of its tabs where it has
// several, and where the panel has no room for all its settings the names of their groups, those shown lit, a click on one
// going to it; under them the settings, and beside these the pictures of the part that its tile does not show, or the
// page's graphic where the part has none.
import type { ComponentChildren } from 'preact';
import { useLayoutEffect, useRef } from 'preact/hooks';
import { PART_PANEL } from '../classNames';
import {
  PanelHeightValues,
  type PartDrawing,
  PartDrawingKinds,
  type UiDetailsDescription,
  type UiPanelGroup,
  type UiPartPanel,
  type UiTargetId,
} from '../generated/descriptions';
import { PageArtwork } from './Artwork';
import { GlassTabs } from './GlassTabs';
import { PartDrawn } from './PartDrawing';
import type { PicturesByPart } from './PartTiles';
import { RUN_AREA } from './scrolling';

/** The class of the panel's bar, and of a panel's room with nothing drawn in it. */
export const PANEL_HEAD = 'panel-head';
export const PANEL_ROOM = 'panel-room';
/** The class of a panel that is only as tall as its settings. */
const FITS_SETTINGS = 'fits-settings';
/** The class of a panel's settings, and of the names of its groups of settings. */
const PANEL_SETTINGS = 'panel-settings';
const PANEL_GROUP = 'panel-group';
/** The mark on a group's name that the panel shows the group's first settings. */
const SHOWN = 'data-shown';
/** What a group's name says of its group: its first setting, by the setting's place. */
const FIRST = 'data-first';

/** The group that the cursor is in: the last one that starts at the cursor's column or before it. */
function groupAt({ groups, cursor }: UiDetailsDescription, names: UiPanelGroup[]): UiTargetId | null {
  const columns = groups.flatMap((group) => group.columns);
  const starts = new Set(names.map(({ first }) => first));
  let start: UiTargetId | null = null;
  for (const { fields } of columns) {
    const first = fields[0]?.target;
    start = first !== undefined && starts.has(first) ? first : start;
    if (fields.some(({ target }) => target === cursor)) {
      return start;
    }
  }
  return null;
}

/** Marks the names of the groups whose first setting the panel's settings show. */
function markShown(names: HTMLElement, settings: Element): void {
  for (const name of names.children) {
    const first = settings.querySelector(`[data-target="${name.getAttribute(FIRST)}"]`);
    name.toggleAttribute(SHOWN, first !== null && first.closest(`[${RUN_AREA}] > [hidden]`) === null);
  }
}

/** The names of a panel's groups of settings, seen only where a row of columns has more than it shows. */
function GroupNames({ details, groups }: { details: UiDetailsDescription; groups: UiPanelGroup[] }) {
  const names = useRef<HTMLDivElement>(null);
  useLayoutEffect(() => {
    const settings = names.current?.closest(`.${PART_PANEL}`)?.querySelector(`.${PANEL_SETTINGS}`);
    const element = names.current;
    if (!element || !settings) {
      return undefined;
    }
    const mark = () => {
      markShown(element, settings);
    };
    mark();
    const watcher = new MutationObserver(mark);
    watcher.observe(settings, { attributes: true, attributeFilter: ['hidden', RUN_AREA], subtree: true });
    return () => {
      watcher.disconnect();
    };
  });
  const chosen = groupAt(details, groups);
  return (
    <div class="panel-groups" ref={names}>
      {groups.map(({ name, target, first }) => (
        <span
          class={first === chosen ? `${PANEL_GROUP} chosen` : PANEL_GROUP}
          title={name}
          data-press-target={target}
          {...{ [FIRST]: first }}
        >
          {name}
        </span>
      ))}
    </div>
  );
}

function PanelHead({ panel, details }: { panel: UiPartPanel; details: UiDetailsDescription }) {
  return (
    <div class={PANEL_HEAD}>
      <span class="tile-title" title={panel.title}>
        {panel.title}
      </span>
      <span class="tile-detail">{panel.detail}</span>
      {panel.tabs && <GlassTabs tabs={panel.tabs} cursor={details.cursor} />}
      {panel.groups.length > 1 && <GroupNames details={details} groups={panel.groups} />}
    </div>
  );
}

const hasPanelPicture = (drawing: PartDrawing) =>
  drawing.kind === PartDrawingKinds.Pictures && drawing.drawn.has_panel_picture;

/** The pictures of the chosen part that only the panel shows, their room there before they arrive; and the page's graphic
 * for a part that has none. */
function PanelPictures({ details, pictures }: { details: UiDetailsDescription; pictures: PicturesByPart }) {
  const tile = details.tabs.labels.find((tab) => tab.is_chosen)?.tile;
  const drawing = tile?.part ? pictures[tile.part] : undefined;
  if (tile?.part && drawing && hasPanelPicture(drawing)) {
    return (
      <div class="panel-pictures">
        <PartDrawn partKey={tile.part} drawing={drawing} isLarge isLit />
      </div>
    );
  }
  return details.artwork && !isArtworkUnderPanel(details) && <PageArtwork artwork={details.artwork} />;
}

/** Whether the page's graphic is at the foot of the page and not in the panel, which ends over it. */
export function isArtworkUnderPanel({ panel }: UiDetailsDescription): boolean {
  return panel?.height === PanelHeightValues.Settings;
}

/** The panel's settings, `children`, and what they say at their foot. */
type PanelShown = {
  panel: UiPartPanel;
  details: UiDetailsDescription;
  pictures: PicturesByPart;
  remarks: ComponentChildren;
  children: ComponentChildren;
};

export function PartPanel({ panel, details, pictures, remarks, children }: PanelShown) {
  return (
    <section class={panel.height === PanelHeightValues.Settings ? `${PART_PANEL} ${FITS_SETTINGS}` : PART_PANEL}>
      <PanelHead panel={panel} details={details} />
      <div class="panel-body">
        <div class={PANEL_SETTINGS}>
          {children}
          {remarks}
        </div>
        <PanelPictures details={details} pictures={pictures} />
      </div>
    </section>
  );
}
