// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
// The details look on the glass, its caption above the glass on a strip of its own: first the page's header, a line of
// fields, where it has one; then the fields above the object's
// tabs, where it has any, each in a box of its own; then its tabs, on tiles with their parts' pictures where the page has
// tiles, the tab box then in the panel of the chosen part, or a clip's row of patterns; at the right of those fields, else
// of the tabs or the patterns, the page's buttons that open windows and turn things on; then the tab box, as
// tall as what its tab shows where the glass has the room and else scrolling up and down inside it, plain text arrows at
// its right where it contains more (answer 1126), with what the chosen tab contains: a drawing over the rest, such as a
// dialog's remarks above its fields or a chord's lists; its column groups top to bottom, a table of fields such as the
// Mod Matrix's, as tall as the longest of the tabs with the same buttons; two blank lines under them a drawing, as a
// scale's keyboard, or directly under a header of fields, as a pattern's piano roll, and over it the one line of the
// moment playing; a blank line under the tab box, the buttons of the boxes that the drawing opens under its notes, and at
// their right the page's own buttons, drawn as its tabs are, such as Listen and Stop, the one the keys' cursor is on
// ringed; at the page's foot, clear of its picture, the tab's remarks, and what the row of its table the cursor is on
// does; and behind them all, at the glass's lower right, the page's picture with its kind in words, where it has one. A
// column is a grid whose tracks are its measures in character cells; the page measures nothing.
import type { ComponentChildren } from 'preact';
import { useRef } from 'preact/hooks';
import { ABOVE_TABS, PAGE_BUTTONS, PAGE_HEADER, TABS_AND_BUTTONS } from '../classNames';
import {
  type LineKind,
  type RowsMap as RowsMapShown,
  UiColumnFrameValues,
  type UiDetailsDescription,
  type UiDragDescription,
  UiDrawingHeightValues,
  UiGroupStyleValues,
  type UiTargetId,
  type UiTileSettings,
  type VisitId,
} from '../generated/descriptions';
import { PageArtwork } from '../widgets/Artwork';
import { BoxButtons } from '../widgets/BoxButtons';
import { ButtonBar, PlacedButtonBar, PlacedButtonRows } from '../widgets/ButtonBar';
import { Drawing } from '../widgets/Drawing';
import { ColumnRow, FIELDS_IN_LINE } from '../widgets/ColumnRow';
import { cursorIn, ShownColumn, targetsOf } from '../widgets/FieldColumn';
import { FieldTable, RowRemarks } from '../widgets/FieldTable';
import { GlassTabs } from '../widgets/GlassTabs';
import { hasTiles, type PicturesByPart, PartTiles } from '../widgets/PartTiles';
import { isArtworkUnderPanel, PANEL_ROOM, PartPanel } from '../widgets/PartPanel';
import { PatternRow } from '../widgets/PatternRow';
import { OVERVIEW_PLAY_HEAD, PlayHead, STEPS_PLAY_HEAD } from '../widgets/PlayHead';
import { dragOf } from '../widgets/dragMarks';
import { RowsMap } from '../widgets/RowsMap';
import { ScrollFrame } from '../widgets/ScrollFrame';
import { useGlassRoom } from '../widgets/room';
import { AREA_END, WHOLE_PAGE, TAB_FRAME } from '../widgets/scrolling';

/** A page's remarks at its foot, a line or more each, the last always in one place over the legend, or over the foot of
 * the window of settings that shows the page; their room left on each tab of a page where another has them, but on one
 * whose drawing takes all the room. */
function Remarks({ details }: { details: UiDetailsDescription }) {
  const { remarks, table, cursor } = details;
  return (
    <div class="page-remarks">
      {remarks.map((remark) => (
        <div>{remark}</div>
      ))}
      {table && <RowRemarks table={table} cursor={cursor} />}
    </div>
  );
}

/** A page's details, which opening of a page it is, the pictures of an instrument's parts, and the drag under way. */
type DetailsShown = {
  details: UiDetailsDescription;
  visit?: VisitId;
  pictures?: PicturesByPart;
  drag?: UiDragDescription | null;
};

/** What the chosen tab holds, top to bottom. */
function TabContents({ details, drag }: { details: UiDetailsDescription; drag: UiDragDescription | null }) {
  return (
    <>
      {details.opening && <Drawing shown={details.opening} cursor={details.cursor} />}
      {(details.groups.length > 0 || details.table) && (
        <div class="tab-body" style={{ '--tab-rows': details.tab_box.rows }}>
          {details.groups.map((group) => (
            <ColumnRow style={group.style} shown={group}>
              {group.columns.map((column) => (
                <ShownColumn
                  column={column}
                  cursor={cursorIn(column, details.cursor)}
                  isBoxed={group.style === UiGroupStyleValues.Columns && details.panel === null}
                  drag={dragOf(targetsOf([column]), drag)}
                />
              ))}
            </ColumnRow>
          ))}
          {details.table && <FieldTable table={details.table} cursor={details.cursor} />}
        </div>
      )}
      {details.grid && <Drawing shown={details.grid} cursor={details.cursor} />}
      {details.grid?.drawing.play_head && <PlayHead over={STEPS_PLAY_HEAD} />}
      {details.grid?.drawing.overview_play_head && <PlayHead over={OVERVIEW_PLAY_HEAD} />}
    </>
  );
}

/** A tab's box, the kind of lines its drawing has, where it has one, and what it holds. */
type UiTabBox = {
  cursor: UiTargetId | null;
  lineKind: LineKind | null;
  groupsAbove: number;
  children: ComponentChildren;
};

/** The box of a tab whose drawing Rust gives as many lines as the box has room for, so that it never scrolls, beside the
 * map of its rows where Rust scrolls those. */
function DrawnTab({ lineKind, groupsAbove, children, rows }: UiTabBox & { rows: RowsMapShown | null }) {
  const box = useRef<HTMLDivElement>(null);
  useGlassRoom(box, lineKind, groupsAbove);
  return (
    <div class={TAB_FRAME}>
      <div class="tab-box drawing" ref={box}>
        {children}
      </div>
      {rows && <RowsMap rows={rows} />}
    </div>
  );
}

/** The box of any other tab, which scrolls its content, a table across too; ending anywhere, since that is boxes of
 * settings, whose rows are no lines of text. */
type UiScrolledTab = UiTabBox & { hasTable: boolean };

function ScrolledTab({ cursor, lineKind, groupsAbove, children, hasTable }: UiScrolledTab) {
  const box = useRef<HTMLDivElement>(null);
  useGlassRoom(box, lineKind, groupsAbove);
  return (
    <ScrollFrame
      frame={{ class: TAB_FRAME }}
      area={{ class: 'tab-box' }}
      areaRef={box}
      cursor={cursor}
      end={AREA_END.Anywhere}
      canScrollAcross={hasTable}
    >
      {children}
    </ScrollFrame>
  );
}

/** The buttons under a page: those of the boxes that open under a pattern's notes, then the page's own at their right,
 * the one the keys' cursor is on ringed. */
function PageButtons({ details }: { details: UiDetailsDescription }) {
  const { buttons, box_buttons, cursor, button_cursor } = details;
  return (
    (buttons.length > 0 || box_buttons.length > 0) && (
      <div class={PAGE_BUTTONS}>
        {box_buttons.length > 0 && <BoxButtons buttons={box_buttons} cursor={cursor} />}
        {buttons.length > 0 && <ButtonBar buttons={buttons} cursor={button_cursor} />}
      </div>
    )
  );
}

/** The line of fields at the top of the page, going on in a second line where the glass is too narrow for all of them. */
function PageHeader({ details }: { details: UiDetailsDescription }) {
  return (
    <div class={`${PAGE_HEADER} ${FIELDS_IN_LINE}`}>
      {details.header.map((column) => (
        <ShownColumn column={column} cursor={cursorIn(column, details.cursor)} isBoxed={false} drag={null} />
      ))}
    </div>
  );
}

/** The fields above the tabs, each in its box, a button among them in none, and at their right the buttons that open
 * windows, a row for each group of them. */
function AboveTabs({ details }: { details: UiDetailsDescription }) {
  return (
    <div class={ABOVE_TABS}>
      {details.above_tabs.map((column) => (
        <ShownColumn
          column={column}
          cursor={cursorIn(column, details.cursor)}
          isBoxed={column.frame === UiColumnFrameValues.Boxed}
          drag={null}
        />
      ))}
      <PlacedButtonRows buttons={details.tab_row_buttons} cursor={details.cursor} />
    </div>
  );
}

/** The settings of the chosen tab as a tile that shows them shows them: its columns and the buttons at their foot. */
function chosenSettings(details: UiDetailsDescription): UiTileSettings {
  return { columns: details.groups.flatMap((group) => group.columns), buttons: details.tab_buttons };
}

/** The slot of the Mod Matrix that the cursor is on, by its row in the table. */
function slotAt({ table, cursor }: UiDetailsDescription): number | null {
  const rows = table?.rows ?? [];
  const at = rows.findIndex(({ cells }) => cells.some((cell) => cell !== null && cell.target === cursor));
  return at < 0 ? null : at;
}

/** The page's tabs: its tiles; or a row of tabs, or on a clip's page the row of its patterns, with the buttons that open
 * windows at the right, where they are not at the right of the fields above the tabs; nothing on a page with none. */
function PageTabs({ details, ...shown }: Required<Pick<DetailsShown, 'details' | 'pictures' | 'drag'>>) {
  const { tabs, cursor, pattern_row: patternRow } = details;
  const buttons = details.above_tabs.length === 0 ? details.tab_row_buttons : [];
  if (patternRow) {
    return <PatternRow row={patternRow} buttons={buttons} cursor={cursor} drag={shown.drag} />;
  }
  if (hasTiles(tabs)) {
    const chosen = chosenSettings(details);
    return <PartTiles tabs={tabs} cursor={cursor} chosen={chosen} slot={slotAt(details)} {...shown} />;
  }
  if (tabs.labels.length === 0 && buttons.length === 0) {
    return null;
  }
  return (
    <div class={TABS_AND_BUTTONS}>
      {tabs.labels.length > 0 && <GlassTabs tabs={tabs} cursor={cursor} />}
      <PlacedButtonBar buttons={buttons} cursor={cursor} />
    </div>
  );
}

const NO_PICTURES: PicturesByPart = {};

/** Whether a page scrolls as a whole where the glass is too short for it: one of tiles, or with lines over its tabs. */
function isScrolledWhole(details: UiDetailsDescription): boolean {
  return details.header.length > 0 || details.above_tabs.length > 0 || hasTiles(details.tabs);
}

/** A page's lines from its top, with its header and the line above its tabs where it has them. */
function PageLines({ details, children }: { details: UiDetailsDescription; children: ComponentChildren }) {
  if (!isScrolledWhole(details)) {
    return <>{children}</>;
  }
  return (
    <ScrollFrame
      frame={{ class: WHOLE_PAGE }}
      area={{ class: 'page-lines' }}
      cursor={details.button_cursor === null ? details.cursor : null}
      end={AREA_END.Anywhere}
    >
      {details.header.length > 0 && <PageHeader details={details} />}
      {details.above_tabs.length > 0 && <AboveTabs details={details} />}
      {children}
    </ScrollFrame>
  );
}

/** A page's details; `visit` tells the page from the page shown before it, so that each page, and each of its tabs, opens
 * with its box at its top. */
export function Details({ details, visit = 0, pictures = NO_PICTURES, drag = null }: DetailsShown) {
  const tab = details.tabs.labels.find((label) => label.is_chosen)?.title ?? '';
  const isRoomFilled = details.grid?.height === UiDrawingHeightValues.Room;
  const page = `${visit} ${tab}`;
  const box = {
    cursor: details.cursor,
    lineKind: details.grid?.drawing.line_kind ?? null,
    groupsAbove: details.groups.length,
  };
  const contents = <TabContents details={details} drag={drag} />;
  const tabBox = isRoomFilled ? (
    <DrawnTab key={page} {...box} rows={details.grid?.drawing.rows_map ?? null}>
      {contents}
    </DrawnTab>
  ) : (
    <ScrolledTab key={page} {...box} hasTable={details.table !== null}>
      {contents}
    </ScrolledTab>
  );
  const { panel } = details;
  const remarks = !isRoomFilled && details.tab_box.has_remarks && <Remarks details={details} />;
  // A page of tiles whose chosen tab has no panel shows its settings in its tile and nothing under the tiles.
  const isUnderTilesEmpty = !panel && hasTiles(details.tabs);
  const hasArtworkAtFoot = isArtworkUnderPanel(details) || (!panel && !isUnderTilesEmpty);
  return (
    <div class="details">
      <PageLines details={details}>
        <PageTabs details={details} pictures={pictures} drag={drag} />
        <UnderTabs details={details} pictures={pictures} remarks={remarks} isEmpty={isUnderTilesEmpty}>
          {tabBox}
        </UnderTabs>
      </PageLines>
      <PageButtons details={details} />
      {!panel && !isUnderTilesEmpty && remarks}
      {hasArtworkAtFoot && details.artwork && <PageArtwork artwork={details.artwork} />}
    </div>
  );
}

/** What is under a page's tabs: the panel of the chosen part, with the tab box in it, on a page of tiles; the room of a
 * panel with nothing drawn in it where the chosen tile shows its own settings; else the tab box. */
type UnderTabsShown = {
  details: UiDetailsDescription;
  pictures: PicturesByPart;
  remarks: ComponentChildren;
  isEmpty: boolean;
  children: ComponentChildren;
};

function UnderTabs({ details, pictures, remarks, isEmpty, children }: UnderTabsShown) {
  if (details.panel) {
    return (
      <PartPanel panel={details.panel} details={details} pictures={pictures} remarks={remarks}>
        {children}
      </PartPanel>
    );
  }
  return isEmpty ? <div class={PANEL_ROOM} /> : <>{children}</>;
}
