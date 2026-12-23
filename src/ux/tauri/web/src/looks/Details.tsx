// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
// The details look on the glass, its caption standing above the glass on a strip of its own: first the object's tabs, a pattern editor's marks at the tabs' right, each its picture and word, a click on it acting; then the tab box, as tall as what its tab shows where the glass has the room and else scrolling up and
// down inside it, plain text arrows at its right where it holds more (answer 1126), holding what the chosen tab holds:
// a drawing over the rest, such as a dialog's remarks above its fields; its column groups top to bottom from the left,
// a group's list first among its columns, such as a clip's patterns before its ORDER, with the marks of the drag under
// way, an effect block's or a Modulators
// slot's columns in a box of their own, a table of fields such as the Mod Matrix's, as tall as the page's tallest
// tab's so that nothing under them moves from tab to tab; two blank lines under them a drawing as the terminal draws
// it, as a scale's keyboard, or directly under a header of fields, as a pattern's piano roll; and under the drawing, sections that open and close, as a
// pattern's steps', and over them the one line of the moment playing; two blank lines under the tab box, the page's own buttons,
// drawn as its tabs are, such as Listen and Stop, the one the keys' cursor is on ringed; and behind them all, at the
// glass's lower right, the page's picture with its kind in words, where it has one. A column is a grid whose
// tracks are its measures in character cells; the page measures nothing.
import type { ComponentChildren } from 'preact';
import { useRef } from 'preact/hooks';
import {
  type LineKind,
  type UiColumnDescription,
  UiColumnFrameValues,
  type UiDetailsDescription,
  type UiDragDescription,
  UiFieldControlKinds,
  type UiFieldDescription,
  type UiTargetId,
} from '../generated/descriptions';
import { PageArtwork } from '../widgets/Artwork';
import { ButtonBar } from '../widgets/ButtonBar';
import { Drawing } from '../widgets/Drawing';
import { ColumnRow } from '../widgets/ColumnRow';
import { BlankLines, FieldRow } from '../widgets/FieldRow';
import { FieldTable } from '../widgets/FieldTable';
import { GlassTable } from '../widgets/GlassTable';
import { GlassTabs } from '../widgets/GlassTabs';
import { PlayHead } from '../widgets/PlayHead';
import { ScrollFrame } from '../widgets/ScrollFrame';
import { Sections } from '../widgets/Sections';
import { useGlassRoom } from '../widgets/room';
import { TAB_FRAME } from '../widgets/scrolling';

function Column({ column, cursor }: { column: UiColumnDescription; cursor: UiTargetId | null }) {
  const { label_cells: label, value_cells: value, pair } = column.measure;
  const cells = { '--label-cells': label, '--value-cells': value };
  const pairCells = pair && { '--first-cells': pair.first_cells, '--second-cells': pair.second_cells };
  const heading = column.fields.findIndex((each) => each.control.kind === UiFieldControlKinds.Heading);
  const field = (each: UiFieldDescription, isUnderMore: boolean) => (
    <FieldRow field={each} cursor={cursor} isInPairs={pair !== undefined} isUnderMore={isUnderMore} />
  );
  const above = column.fields_above_heading;
  const under = heading === -1 ? column.fields.length : heading + 1;
  return (
    <div class={pair ? 'column with-pairs' : 'column'} style={{ ...cells, ...pairCells }}>
      <BlankLines count={column.blank_lines_above} />
      {column.fields.slice(0, above).map((each) => field(each, false))}
      {column.heading !== null && <div class="column-heading">{column.heading}</div>}
      {column.fields.slice(above, under).map((each) => field(each, false))}
      {column.fields.slice(under).map((each) => field(each, true))}
    </div>
  );
}

/** Columns that stand side by side, in one box or in none, shown or hidden together. */
type UiColumnRun = { isBoxed: boolean; columns: UiColumnDescription[] };

/** A group's columns in the runs that stand side by side: each unboxed column alone, but the names of a tab's items
 * with the column after them, the chosen item's; and each boxed column with the columns joined to its box after it, so
 * that a box is shown or hidden whole. */
function columnRuns(columns: UiColumnDescription[]): UiColumnRun[] {
  const runs: UiColumnRun[] = [];
  for (const column of columns) {
    const last = runs.at(-1);
    const isAfterItems = last?.columns.at(-1)?.frame === UiColumnFrameValues.Items;
    if (last && (isAfterItems || column.frame === UiColumnFrameValues.Joined)) {
      last.columns.push(column);
    } else {
      runs.push({ isBoxed: column.frame === UiColumnFrameValues.Boxed, columns: [column] });
    }
  }
  return runs;
}

/** Whether any drawing of the tab box shows where the line of the moment playing can stand, so that the box has one. */
function hasPlayHead(details: UiDetailsDescription): boolean {
  const drawings = [details.grid, ...details.sections.map((section) => section.grid)];
  return drawings.some((drawing) => drawing?.drawing.play_head);
}

/** A page's details, how many pages stand open up to it, and the drag under way. */
type DetailsShown = { details: UiDetailsDescription; depth?: number; drag?: UiDragDescription | null };

/** What the chosen tab holds, top to bottom. */
function TabContents({ details, drag }: { details: UiDetailsDescription; drag: UiDragDescription | null }) {
  return (
    <>
      {details.opening && <Drawing shown={details.opening} cursor={details.cursor} />}
      {(details.groups.length > 0 || details.table) && (
        <div class="tab-body" style={{ '--tab-rows': details.tab_box.rows }}>
          {details.groups.map((group) => (
            <ColumnRow style={group.style} shown={group}>
              {group.list && <GlassTable list={group.list} cursor={details.cursor} drag={drag} />}
              {columnRuns(group.columns).map((run) => {
                const columns = run.columns.map((column) => <Column column={column} cursor={details.cursor} />);
                const box = run.isBoxed ? 'column-box' : 'column-run';
                return columns.length > 1 || run.isBoxed ? <div class={box}>{columns}</div> : columns;
              })}
            </ColumnRow>
          ))}
          {details.table && <FieldTable table={details.table} cursor={details.cursor} />}
        </div>
      )}
      {details.grid && <Drawing shown={details.grid} cursor={details.cursor} />}
      {details.sections.length > 0 && <Sections sections={details.sections} cursor={details.cursor} />}
      {details.closing && <Drawing shown={details.closing} cursor={details.cursor} />}
      {hasPlayHead(details) && <PlayHead />}
    </>
  );
}

/** A tab's box, the kind of lines its drawing has, where it has one, and what it holds. */
type UiTabBox = { cursor: UiTargetId | null; lineKind: LineKind | null; children: ComponentChildren };

/** The box of a tab that draws alone, whose drawing Rust gives as many lines as the box has room for, so that it never
 * scrolls. */
function DrawnTab({ lineKind, children }: UiTabBox) {
  const box = useRef<HTMLDivElement>(null);
  useGlassRoom(box, lineKind);
  return (
    <div class={TAB_FRAME}>
      <div class="tab-box drawing" ref={box}>
        {children}
      </div>
    </div>
  );
}

/** The box of any other tab, which scrolls what it holds. */
function ScrolledTab({ cursor, lineKind, children }: UiTabBox) {
  const box = useRef<HTMLDivElement>(null);
  useGlassRoom(box, lineKind);
  return (
    <ScrollFrame frame={{ class: TAB_FRAME }} area={{ class: 'tab-box' }} areaRef={box} cursor={cursor}>
      {children}
    </ScrollFrame>
  );
}

/** A page's details; `depth`, how many pages stand open up to it, tells it from the page opened over it, so that each
 * page, and each of its tabs, opens with its box at its top. */
export function Details({ details, depth = 0, drag = null }: DetailsShown) {
  const tab = details.tabs.labels.find((label) => label.is_chosen)?.title ?? '';
  const isDrawingAlone = details.grid !== null && details.sections.length === 0;
  const TabBox = isDrawingAlone ? DrawnTab : ScrolledTab;
  return (
    <div class="details">
      {details.tabs.labels.length > 0 && (
        <div class="tabs-and-marks">
          <GlassTabs tabs={details.tabs} cursor={details.cursor} />
          {details.marks.length > 0 && (
            <div class="page-marks">
              <ButtonBar buttons={details.marks} />
            </div>
          )}
        </div>
      )}
      <TabBox key={`${depth} ${tab}`} cursor={details.cursor} lineKind={details.grid?.drawing.line_kind ?? null}>
        <TabContents details={details} drag={drag} />
      </TabBox>
      {details.buttons.length > 0 && (
        <div class="page-buttons">
          <ButtonBar buttons={details.buttons} cursor={details.button_cursor} />
        </div>
      )}
      {details.artwork && <PageArtwork artwork={details.artwork} />}
    </div>
  );
}
