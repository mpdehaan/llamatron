// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
// A list drawn as one table on the glass, as an LCD shows a table: a heading row where the columns have titles,
// aligned columns each as wide as its measure in character cells and no wider, the one gap between columns, rows that
// touch, the cursor's row inverted with its mark, the chosen row's dot where the cursor is elsewhere, each row's light,
// each row's picture at the table's right edge, the table then as wide as its room, and the row that adds an item. Where the list shows a fixed number of rows, they stand in a box that scrolls, a blank
// line at its top inside, under its title, which stands flush with the box's left edge with a blank line under it.
import type { UiListDescription, UiListRow, UiTargetId } from '../generated/descriptions';
import { ICON_DRAWINGS, Icon } from '../icons';
import { Light } from './Light';
import { ScrollBox } from './ScrollBox';

function Row({ row, cursor, chosen }: { row: UiListRow; cursor: UiTargetId | null; chosen: UiTargetId | null }) {
  const marks = [
    row.target === cursor && 'cursor',
    row.target === chosen && 'chosen',
    row.is_new_item && 'new-item',
  ].filter(Boolean);
  return (
    <div class={['table-row', ...marks].join(' ')} data-target={row.target}>
      <span class="cursor-mark" />
      {row.cells.map((cell) => (
        <span class="cell">{cell}</span>
      ))}
      {row.light !== null && <Light light={row.light} />}
      {row.icon !== null && (
        <span class="row-icon">
          <Icon icon={ICON_DRAWINGS[row.icon]} />
        </span>
      )}
    </div>
  );
}

/** The table's columns as its rows' grid: the cursor's mark, each column's measure in cells, rounded up to a whole
 * pixel, so that a text of as many characters in the numbers' type, whose letters the browser places a hair wider than
 * the glass's, still fits whole; the lights where a row has one; and the pictures where a row has one, in the room
 * left over, each at its right. */
function columns(list: UiListDescription): string {
  const measures = list.headings.map((heading) => `round(up, ${heading.cells} * var(--glass-cell), 1px)`);
  const lights = list.rows.some((row) => row.light !== null) ? ['var(--light-size)'] : [];
  const icons = hasIcons(list) ? ['minmax(var(--icon-size), 1fr)'] : [];
  return ['var(--cursor-mark-width)', ...measures, ...lights, ...icons].join(' ');
}

function hasIcons(list: UiListDescription): boolean {
  return list.rows.some((row) => row.icon !== null);
}

export function GlassTable({ list, cursor }: { list: UiListDescription; cursor: UiTargetId | null }) {
  const hasHeadings = list.headings.some((heading) => heading.title !== '');
  const rows = list.rows.map((row) => <Row row={row} cursor={cursor} chosen={list.chosen} />);
  const isBoxed = list.shown_rows !== null;
  return (
    <div class={hasIcons(list) ? 'table with-icons' : 'table'} style={{ '--table-columns': columns(list) }}>
      {hasHeadings && isBoxed && (
        <div class="box-title">
          {list.headings.map((heading) => (
            <span>{heading.title}</span>
          ))}
        </div>
      )}
      {hasHeadings && !isBoxed && (
        <div class="table-row heading">
          <span class="cursor-mark" />
          {list.headings.map((heading) => (
            <span class="cell">{heading.title}</span>
          ))}
        </div>
      )}
      {list.shown_rows === null ? (
        rows
      ) : (
        <ScrollBox rows={list.shown_rows} cursor={cursor}>
          {rows}
        </ScrollBox>
      )}
    </div>
  );
}
