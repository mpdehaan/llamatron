// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
// The details look on the glass, its caption standing above the glass on a strip of its own: first the object's sides
// and tabs, a pattern editor's marks at the tabs' right, each its picture and word, a click on it acting; then the tab box, as tall as what its tab shows where the glass has the room and else scrolling up and
// down inside it, plain text arrows at its right where it holds more (answer 1126), holding what the chosen tab holds:
// a drawing over the rest, such as a dialog's remarks above its fields; a list such as a clip's patterns, with the
// marks of the drag under way, its column groups top to bottom from the left, an effect block's or a Modulators
// slot's columns in a box of their own, a table of fields such as the Mod Matrix's, as tall as the page's tallest
// tab's so that nothing under them moves from tab to tab; two blank lines under them a drawing as the terminal draws
// it, as a scale's keyboard, or directly under a header of fields, as a pattern's piano roll; and under the drawing, sections that open and close, as a
// pattern's steps', and over them the one line of the moment playing; two blank lines under the tab box, the page's own buttons,
// drawn as its tabs are, such as Listen and Stop, the one the keys' cursor is on ringed. A column is a grid whose
// tracks are its measures in character cells; the page measures nothing.
import type {
  UiColumnDescription,
  UiDetailsDescription,
  UiDragDescription,
  UiTargetId,
} from '../generated/descriptions';
import { ButtonBar } from '../widgets/ButtonBar';
import { Drawing } from '../widgets/Drawing';
import { ColumnRow } from '../widgets/ColumnRow';
import { FieldRow } from '../widgets/FieldRow';
import { FieldTable } from '../widgets/FieldTable';
import { GlassTable } from '../widgets/GlassTable';
import { GlassTabs } from '../widgets/GlassTabs';
import { PlayHead } from '../widgets/PlayHead';
import { ScrollArrows } from '../widgets/ScrollBox';
import { Sections } from '../widgets/Sections';
import { useGlassRoom } from '../widgets/room';
import { SCROLLED_BY_ARROWS, SCROLL_AREA, TAB_FRAME, useCursorInView, useOverflowMark } from '../widgets/scrolling';

function Column({ column, cursor }: { column: UiColumnDescription; cursor: UiTargetId | null }) {
  const cells = { '--label-cells': column.measure.label_cells, '--value-cells': column.measure.value_cells };
  const field = (each: UiColumnDescription['fields'][number]) => (
    <FieldRow field={each} isCursor={each.target === cursor} />
  );
  const above = column.fields_above_heading;
  return (
    <div class="column" style={cells}>
      {Array.from({ length: column.blank_lines_above }, () => (
        <div class="column-blank" />
      ))}
      {column.fields.slice(0, above).map(field)}
      {column.heading !== null && <div class="column-heading">{column.heading}</div>}
      {column.fields.slice(above).map(field)}
    </div>
  );
}

/** A group's columns in the runs that stand side by side: each unboxed column alone, and each boxed column with the
 * columns joined to its box after it, so that a box is shown or hidden whole. */
function boxes(columns: UiColumnDescription[]): UiColumnDescription[][] {
  const runs: UiColumnDescription[][] = [];
  for (const column of columns) {
    const last = runs.at(-1);
    if (column.frame === 'Joined' && last) {
      last.push(column);
    } else {
      runs.push([column]);
    }
  }
  return runs;
}

/** Whether any drawing of the tab box shows where the line of the moment playing can stand, so that the box has one. */
function hasPlayHead(details: UiDetailsDescription): boolean {
  const drawings = [details.grid, ...details.sections.map((section) => section.grid)];
  return drawings.some((drawing) => drawing?.drawing.play_head);
}

export function Details({ details, drag = null }: { details: UiDetailsDescription; drag?: UiDragDescription | null }) {
  const box = useCursorInView(details.cursor);
  const frame = useOverflowMark();
  useGlassRoom(box, details.grid?.drawing.line_kind ?? null);
  const hasSections = details.sections.length > 0;
  const isDrawingAlone = details.grid !== null && !hasSections;
  const kind = isDrawingAlone ? 'tab-box drawing' : `${SCROLL_AREA} tab-box`;
  return (
    <div class="details">
      {details.sides.labels.length > 0 && <GlassTabs tabs={details.sides} kind="sides" cursor={details.cursor} />}
      {details.tabs.labels.length > 0 && (
        <div class="tabs-and-marks">
          <GlassTabs tabs={details.tabs} kind="tabs" cursor={details.cursor} />
          {details.marks.length > 0 && (
            <div class="page-marks">
              <ButtonBar buttons={details.marks} />
            </div>
          )}
        </div>
      )}
      <div class={`${TAB_FRAME} ${SCROLLED_BY_ARROWS}`} ref={frame}>
        <div class={kind} ref={box}>
          {details.opening && <Drawing shown={details.opening} cursor={details.cursor} />}
          {(details.list || details.groups.length > 0 || details.table) && (
            <div class="tab-body" style={{ '--tab-rows': details.tab_box.rows }}>
              {details.list && <GlassTable list={details.list} cursor={details.cursor} drag={drag} />}
              {details.groups.map((group) => (
                <ColumnRow style={group.style}>
                  {boxes(group.columns).map((run) =>
                    run[0].frame === 'Unboxed' ? (
                      <Column column={run[0]} cursor={details.cursor} />
                    ) : (
                      <div class="column-box">
                        {run.map((column) => (
                          <Column column={column} cursor={details.cursor} />
                        ))}
                      </div>
                    ),
                  )}
                </ColumnRow>
              ))}
              {details.table && <FieldTable table={details.table} cursor={details.cursor} />}
            </div>
          )}
          {details.grid && <Drawing shown={details.grid} cursor={details.cursor} />}
          {hasSections && <Sections sections={details.sections} cursor={details.cursor} />}
          {hasSections && details.closing && <Drawing shown={details.closing} cursor={details.cursor} />}
          {hasPlayHead(details) && <PlayHead />}
        </div>
        <ScrollArrows />
      </div>
      {details.buttons.length > 0 && (
        <div class="page-buttons">
          <ButtonBar buttons={details.buttons} cursor={details.button_cursor} />
        </div>
      )}
      {details.legend.length > 0 && (
        <div class="page-legend">
          {details.legend.map((key) => (
            <span class="page-legend-key" data-action={key.command}>
              <span class="page-legend-keys">{key.keys}</span>
              <span class="page-legend-title" title={key.title}>
                {key.title}
              </span>
            </span>
          ))}
        </div>
      )}
    </div>
  );
}
