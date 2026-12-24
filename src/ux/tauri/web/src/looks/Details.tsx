// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
// The details look on the glass, its caption standing above the glass on a strip of its own: first the fields above the
// object's tabs, where it has any, each in a box of its own, with the page's buttons at their right; then its tabs, on
// tiles with their parts' pictures where the page has tiles, the chosen part's then large beside its settings; a pattern editor's marks at the tabs' right, each its picture and word, a click on it acting; then the tab box, as tall as what its tab shows where the glass has the room and else scrolling up and
// down inside it, plain text arrows at its right where it holds more (answer 1126), holding what the chosen tab holds:
// a drawing over the rest, such as a dialog's remarks above its fields; its column groups top to bottom from the left,
// a group's list first among its columns, such as a clip's patterns before its ORDER, with the marks of the drag under
// way, an effect block's or a Modulators
// slot's columns in a box of their own, a table of fields such as the Mod Matrix's, as tall as the longest of the tabs
// with the same buttons; two blank lines under them a drawing as the terminal draws
// it, as a scale's keyboard, or directly under a header of fields, as a pattern's piano roll; and under the drawing, sections that open and close, as a
// pattern's steps', and over them the one line of the moment playing; a blank line under the tab box, the page's own buttons,
// drawn as its tabs are, such as Listen and Stop, the one the keys' cursor is on ringed; at the page's foot, clear of its
// picture, the tab's remarks, and what the row of its table the cursor is on does; and behind them all, at the
// glass's lower right, the page's picture with its kind in words, where it has one. A column is a grid whose
// tracks are its measures in character cells; the page measures nothing.
import type { ComponentChildren } from 'preact';
import { memo } from 'preact/compat';
import { useRef } from 'preact/hooks';
import { ABOVE_TABS, PAGE_BUTTONS } from '../classNames';
import {
  type LineKind,
  type PartDrawing,
  type ScrolledRows,
  type UiColumnDescription,
  UiColumnFrameValues,
  type UiDetailsDescription,
  type UiDragDescription,
  UiDragLookKinds,
  UiDrawingHeightValues,
  type UiFieldDescription,
  UiGroupStyleValues,
  type UiTargetId,
} from '../generated/descriptions';
import { PageArtwork } from '../widgets/Artwork';
import { ButtonBar } from '../widgets/ButtonBar';
import { Drawing } from '../widgets/Drawing';
import { ColumnRow } from '../widgets/ColumnRow';
import { ColumnHeading, FieldRow } from '../widgets/FieldRow';
import { FieldTable, RowRemarks } from '../widgets/FieldTable';
import { GlassTable } from '../widgets/GlassTable';
import { GlassTabs } from '../widgets/GlassTabs';
import { hasTiles, type PicturesByPart, PartTiles } from '../widgets/PartTiles';
import { hasLarge, LargeDrawing } from '../widgets/PartDrawing';
import { OVERVIEW_PLAY_HEAD, PlayHead, STEPS_PLAY_HEAD } from '../widgets/PlayHead';
import { dragMarks, dragOf } from '../widgets/dragMarks';
import { RowsBar } from '../widgets/RowsBar';
import { ScrollFrame } from '../widgets/ScrollFrame';
import { Sections } from '../widgets/Sections';
import { useGlassRoom } from '../widgets/room';
import { AREA_END, COLUMN_BOX, COLUMN_STACK, WHOLE_PAGE, TAB_FRAME } from '../widgets/scrolling';

/** A column of fields, in a box of its own or in none, as beside others in one box or over a pattern's drawing; and the
 * drag under way that touches it. */
type UiColumnShown = {
  column: UiColumnDescription;
  cursor: UiTargetId | null;
  isBoxed: boolean;
  drag: UiDragDescription | null;
};

/** The targets of the fields of columns. */
function targetsOf(columns: UiColumnDescription[]): UiTargetId[] {
  return columns.flatMap((column) => column.fields.map((field) => field.target));
}

/** Whether a drag moves boxes of settings whole, as an effect's, and not a row of one, as a tab's item. */
function isOfBoxes(drag: UiDragDescription | null): boolean {
  return drag?.look.kind === UiDragLookKinds.NamedBox;
}

/** The marks on a box of settings of the drag under way, where it moves such boxes. */
function boxMarks(columns: UiColumnDescription[], drag: UiDragDescription | null): string[] {
  return isOfBoxes(drag) ? targetsOf(columns).flatMap((target) => dragMarks(target, drag)) : [];
}

/** A column with the marks of the drag under way, on its box or on its rows by what the drag moves. */
function Column({ column, cursor, isBoxed, drag }: UiColumnShown) {
  const { label_cells: label, value_cells: value, gauge_text_cells: gaugeText, pair } = column.measure;
  const cells = {
    '--label-cells': label,
    '--value-cells': value,
    '--gauge-text-cells': gaugeText,
    '--blank-lines': column.blank_lines_above,
  };
  const pairCells = pair && { '--first-cells': pair.first_cells, '--second-cells': pair.second_cells };
  const isItems = column.frame === UiColumnFrameValues.Items;
  const rowDrag = isOfBoxes(drag) ? null : drag;
  const field = (each: UiFieldDescription) => <FieldRow field={each} cursor={cursor} drag={rowDrag} />;
  const { heading, detail_headings: details, heading_target: target } = column;
  const marks = isBoxed ? boxMarks([column], drag) : [];
  const classes = ['column', pair && 'with-pairs', isBoxed && 'box', isItems && 'items', ...marks].filter(Boolean);
  return (
    <div class={classes.join(' ')} style={{ ...cells, ...pairCells }}>
      {heading !== null && <ColumnHeading heading={heading} details={details} target={target} />}
      {column.fields.map(field)}
    </div>
  );
}

/** A column drawn again only where its description is another than the one drawn or the cursor enters, moves in or
 * leaves it. */
const ShownColumn = memo(Column);

/** The cursor as a column takes it: none where it is on none of its fields. */
function cursorIn(column: UiColumnDescription, cursor: UiTargetId | null): UiTargetId | null {
  const isInside = column.fields.some((field) => field.target === cursor || field.second?.field?.target === cursor);
  return isInside ? cursor : null;
}

/** The classes of a box of one column or more. */
const OUTLINED_BOX = `${COLUMN_BOX} box`;

/** Columns side by side, in one box or in none, shown or hidden together with those of the boxes under them. */
type UiColumnRun = { isBoxed: boolean; columns: UiColumnDescription[]; under: UiColumnDescription[][] };

/** A group's columns in the runs that are side by side: each unboxed column alone, but the names of a tab's items with
 * the column after them, the chosen item's; and each boxed column with the columns joined to its box after it and the
 * boxes stacked under it, so that a box is shown or hidden whole. */
function columnRuns(columns: UiColumnDescription[]): UiColumnRun[] {
  const runs: UiColumnRun[] = [];
  for (const column of columns) {
    const last = runs.at(-1);
    const isAfterItems = last?.columns.at(-1)?.frame === UiColumnFrameValues.Items;
    if (last && column.frame === UiColumnFrameValues.Stacked) {
      last.under.push([column]);
    } else if (last && (isAfterItems || column.frame === UiColumnFrameValues.Joined)) {
      (last.under.at(-1) ?? last.columns).push(column);
    } else {
      runs.push({ isBoxed: column.frame === UiColumnFrameValues.Boxed, columns: [column], under: [] });
    }
  }
  return runs;
}

/** A run's columns, in their box where they have one, and the boxes stacked under it, the marks of a drag that touches
 * the run on each box or in it. */
function ColumnsOfRun({ run, details, isInBoxes, drag }: UiRunShown) {
  const isInBox = run.isBoxed || run.under.length > 0;
  const shown = (columns: UiColumnDescription[]) =>
    columns.map((column) => (
      <ShownColumn
        column={column}
        cursor={cursorIn(column, details.cursor)}
        isBoxed={!isInBox && isInBoxes}
        drag={isInBox ? null : dragOf(targetsOf([column]), drag)}
      />
    ));
  const box = (columns: UiColumnDescription[]) => (
    <div class={[OUTLINED_BOX, ...boxMarks(columns, drag)].join(' ')}>{shown(columns)}</div>
  );
  if (run.under.length > 0) {
    return <div class={COLUMN_STACK}>{[run.columns, ...run.under].map(box)}</div>;
  }
  if (run.isBoxed) {
    return box(run.columns);
  }
  const columns = shown(run.columns);
  return columns.length > 1 ? <div class="column-run">{columns}</div> : <>{columns}</>;
}

/** A run of columns, the page's details, whether the columns of its group are boxes of settings, and the drag under
 * way. */
type UiRunShown = {
  run: UiColumnRun;
  details: UiDetailsDescription;
  isInBoxes: boolean;
  drag: UiDragDescription | null;
};

/** Whether any drawing of the tab box shows where the line of the moment playing can stand, so that the box has one. */
function hasPlayHead(details: UiDetailsDescription): boolean {
  const drawings = [details.grid, ...details.sections.map((section) => section.grid)];
  return drawings.some((drawing) => drawing?.drawing.play_head);
}

/** A page's remarks at its foot, a line or more each, the last always in one place over the legend; their room left on
 * each tab of a page where another has them, but on one whose drawing takes all the room. */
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

/** A page's details, how many pages are open up to it, the pictures of an instrument's parts, and the drag under way. */
type DetailsShown = {
  details: UiDetailsDescription;
  depth?: number;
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
              {group.list && <GlassTable list={group.list} cursor={details.cursor} drag={drag} isBoxed />}
              {columnRuns(group.columns).map((run) => (
                <ColumnsOfRun
                  run={run}
                  details={details}
                  isInBoxes={group.style === UiGroupStyleValues.Columns}
                  drag={drag}
                />
              ))}
            </ColumnRow>
          ))}
          {details.table && <FieldTable table={details.table} cursor={details.cursor} />}
        </div>
      )}
      {details.grid && <Drawing shown={details.grid} cursor={details.cursor} />}
      {details.sections.length > 0 && <Sections sections={details.sections} cursor={details.cursor} />}
      {details.closing && <Drawing shown={details.closing} cursor={details.cursor} />}
      {hasPlayHead(details) && <PlayHead over={STEPS_PLAY_HEAD} />}
      {details.grid?.drawing.overview_play_head && <PlayHead over={OVERVIEW_PLAY_HEAD} />}
    </>
  );
}

/** A tab's box, the kind of lines its drawing has, where it has one, and what it holds. */
type UiTabBox = { cursor: UiTargetId | null; lineKind: LineKind | null; children: ComponentChildren };

/** The box of a tab whose drawing Rust gives as many lines as the box has room for, so that it never scrolls, beside the
 * bar of its rows where Rust scrolls those. */
function DrawnTab({ lineKind, children, rows }: UiTabBox & { rows: ScrolledRows | null }) {
  const box = useRef<HTMLDivElement>(null);
  useGlassRoom(box, lineKind);
  return (
    <div class={TAB_FRAME}>
      <div class="tab-box drawing" ref={box}>
        {children}
      </div>
      {rows && <RowsBar rows={rows} />}
    </div>
  );
}

/** The box of any other tab, which scrolls its content, a table across too; ending anywhere where that is boxes of
 * settings, whose rows are no lines of text. */
type UiScrolledTab = UiTabBox & { hasBoxes: boolean; hasTable: boolean };

function ScrolledTab({ cursor, lineKind, children, hasBoxes, hasTable }: UiScrolledTab) {
  const box = useRef<HTMLDivElement>(null);
  useGlassRoom(box, lineKind);
  const end = hasBoxes ? AREA_END.Anywhere : AREA_END.WholeLine;
  return (
    <ScrollFrame
      frame={{ class: TAB_FRAME }}
      area={{ class: 'tab-box' }}
      areaRef={box}
      cursor={cursor}
      end={end}
      canScrollAcross={hasTable}
    >
      {children}
    </ScrollFrame>
  );
}

/** The page's own buttons, the one the keys' cursor is on ringed. */
function PageButtons({ details }: { details: UiDetailsDescription }) {
  return (
    details.buttons.length > 0 && (
      <div class={PAGE_BUTTONS}>
        <ButtonBar buttons={details.buttons} cursor={details.button_cursor} />
      </div>
    )
  );
}

/** The fields above the tabs, each in its box, and the page's buttons at their right. */
function AboveTabs({ details }: { details: UiDetailsDescription }) {
  return (
    <div class={ABOVE_TABS}>
      {details.above_tabs.map((column) => (
        <ShownColumn column={column} cursor={cursorIn(column, details.cursor)} isBoxed drag={null} />
      ))}
      <PageButtons details={details} />
    </div>
  );
}

/** The page's tabs: its tiles, or a row of tabs with the page's marks at its right. */
function PageTabs({ details, ...shown }: Required<Pick<DetailsShown, 'details' | 'pictures' | 'drag'>>) {
  if (hasTiles(details.tabs)) {
    return <PartTiles tabs={details.tabs} cursor={details.cursor} {...shown} />;
  }
  return (
    <div class="tabs-and-marks">
      <GlassTabs tabs={details.tabs} cursor={details.cursor} />
      {details.marks.length > 0 && (
        <div class="page-marks">
          <ButtonBar buttons={details.marks} />
        </div>
      )}
    </div>
  );
}

/** What the part whose tab is chosen shows large; none on a page without tiles. */
function chosenLarge(details: UiDetailsDescription, pictures: PicturesByPart): PartDrawing | null {
  const part = details.tabs.labels.find((tab) => tab.is_chosen)?.tile?.part;
  const drawing = part ? pictures[part] : undefined;
  return drawing && hasLarge(drawing) ? drawing : null;
}

const NO_PICTURES: PicturesByPart = {};

/** The chosen tab's box, and under a page's tiles what the chosen part shows large beside it. */
function UnderTabs(shown: { isUnderTiles: boolean; large: PartDrawing | null; children: ComponentChildren }) {
  if (!shown.isUnderTiles) {
    return <>{shown.children}</>;
  }
  return (
    <div class="under-tiles">
      {shown.children}
      {shown.large && <LargeDrawing drawing={shown.large} />}
    </div>
  );
}

/** A page's lines from its top: one with a line above its tabs scrolls as a whole where the glass is too short for it. */
function PageLines({ details, children }: { details: UiDetailsDescription; children: ComponentChildren }) {
  if (details.above_tabs.length === 0) {
    return <>{children}</>;
  }
  return (
    <ScrollFrame
      frame={{ class: WHOLE_PAGE }}
      area={{ class: 'page-lines' }}
      cursor={details.button_cursor === null ? details.cursor : null}
      end={AREA_END.Anywhere}
    >
      <AboveTabs details={details} />
      {children}
    </ScrollFrame>
  );
}

/** A page's details; `depth`, how many pages stand open up to it, tells it from the page opened over it, so that each
 * page, and each of its tabs, opens with its box at its top. */
export function Details({ details, depth = 0, pictures = NO_PICTURES, drag = null }: DetailsShown) {
  const tab = details.tabs.labels.find((label) => label.is_chosen)?.title ?? '';
  const isRoomFilled = details.grid?.height === UiDrawingHeightValues.Room;
  const hasBoxes = details.table !== null || details.groups.some((group) => group.style === UiGroupStyleValues.Columns);
  const page = `${depth} ${tab}`;
  const box = { cursor: details.cursor, lineKind: details.grid?.drawing.line_kind ?? null };
  const contents = <TabContents details={details} drag={drag} />;
  return (
    <div class="details">
      <PageLines details={details}>
        {details.tabs.labels.length > 0 && <PageTabs details={details} pictures={pictures} drag={drag} />}
        {isRoomFilled ? (
          <DrawnTab key={page} {...box} rows={details.grid?.drawing.scrolled_rows ?? null}>
            {contents}
          </DrawnTab>
        ) : (
          <UnderTabs isUnderTiles={hasTiles(details.tabs)} large={chosenLarge(details, pictures)}>
            <ScrolledTab key={page} {...box} hasBoxes={hasBoxes} hasTable={details.table !== null}>
              {contents}
            </ScrolledTab>
          </UnderTabs>
        )}
      </PageLines>
      {details.above_tabs.length === 0 && <PageButtons details={details} />}
      {!isRoomFilled && details.tab_box.has_remarks && <Remarks details={details} />}
      {details.artwork && <PageArtwork artwork={details.artwork} />}
    </div>
  );
}
