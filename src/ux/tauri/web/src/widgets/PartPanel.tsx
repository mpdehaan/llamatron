// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
// The panel under a page's tiles: at its top the name of the part shown, what it is, and where the panel has no room for
// all its settings the names of their groups, those shown lit, a click on one going to it; under them the settings, and
// beside these the part's pictures large, or the page's graphic where the part has none.
import type { ComponentChildren } from 'preact';
import { useLayoutEffect, useRef } from 'preact/hooks';
import {
  type PartDrawing,
  PartDrawingKinds,
  type UiDetailsDescription,
  type UiPanelGroup,
  type UiPartPanel,
  type UiTargetId,
} from '../generated/descriptions';
import { PageArtwork } from './Artwork';
import { hasDrawing } from './drawPart';
import { PartDrawn } from './PartDrawing';
import type { PicturesByPart } from './PartTiles';
import { COLUMN_ROW, RUN_AREA } from './scrolling';

/** The class of the panel, of its bar, of the names of its groups of settings, and of a panel's room with nothing drawn in
 * it. */
export const PART_PANEL = 'part-panel';
export const PANEL_HEAD = 'panel-head';
export const PANEL_GROUP = 'panel-group';
export const PANEL_ROOM = 'panel-room';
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
    if (cursor !== null && fields.some(({ target, second }) => target === cursor || second?.field?.target === cursor)) {
      return start;
    }
  }
  return null;
}

/** Marks the names of the groups whose first setting the row of columns shows. */
function markShown(names: HTMLElement, row: Element): void {
  for (const name of names.children) {
    const first = row.querySelector(`[data-target="${name.getAttribute(FIRST)}"]`);
    name.toggleAttribute(SHOWN, first !== null && first.closest(`[${RUN_AREA}] > [hidden]`) === null);
  }
}

/** The names of a panel's groups of settings, seen only where the row of columns has more than it shows. */
function GroupNames({ details, groups }: { details: UiDetailsDescription; groups: UiPanelGroup[] }) {
  const names = useRef<HTMLDivElement>(null);
  useLayoutEffect(() => {
    const row = names.current?.closest(`.${PART_PANEL}`)?.querySelector(`.${COLUMN_ROW}`);
    const element = names.current;
    if (!element || !row) {
      return undefined;
    }
    const mark = () => {
      markShown(element, row);
    };
    mark();
    const watcher = new MutationObserver(mark);
    watcher.observe(row, { attributes: true, attributeFilter: ['hidden', RUN_AREA], subtree: true });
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
      <span class="tile-title">{panel.title}</span>
      <span class="tile-detail">{panel.detail}</span>
      {panel.groups.length > 1 && <GroupNames details={details} groups={panel.groups} />}
    </div>
  );
}

/** The slot of the Mod Matrix that the cursor is on, by its row in the table. */
function slotAt({ table, cursor }: UiDetailsDescription): number | null {
  const rows = table?.rows ?? [];
  const at = rows.findIndex(({ cells }) => cells.some((cell) => cell !== null && cell.target === cursor));
  return at < 0 ? null : at;
}

const isDrawnLarge = (drawing: PartDrawing) => drawing.kind === PartDrawingKinds.Figure || hasDrawing(drawing);

/** What the chosen part shows large; none for a part that is off. */
function PanelPictures({ details, pictures }: { details: UiDetailsDescription; pictures: PicturesByPart }) {
  const tile = details.tabs.labels.find((tab) => tab.is_chosen)?.tile;
  const drawing = tile?.part ? pictures[tile.part] : undefined;
  if (tile?.part && drawing && isDrawnLarge(drawing)) {
    return (
      <div class="panel-pictures">
        <PartDrawn partKey={tile.part} drawing={drawing} isLarge slot={slotAt(details)} />
      </div>
    );
  }
  return details.artwork && <PageArtwork artwork={details.artwork} />;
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
    <section class={PART_PANEL}>
      <PanelHead panel={panel} details={details} />
      <div class="panel-body">
        <div class="panel-settings">
          {children}
          {remarks}
        </div>
        <PanelPictures details={details} pictures={pictures} />
      </div>
    </section>
  );
}
