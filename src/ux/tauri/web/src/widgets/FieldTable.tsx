// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
// A table of fields on the glass, as the Mod Matrix's lanes: a heading row, each column as wide as its measure in
// character cells; each row under its label, a field in each cell it has one in, the cursor's cell filled as a
// setting's row is; the whole in one box. What the cursor's row does is a remark of the page's.
import { CURSOR } from '../classNames';
import type { UiFieldTable, UiTargetId } from '../generated/descriptions';
import { columnWidth } from './columnWidth';
import { Value } from './FieldRow';
import { gaugeTextCells } from './Gauge';

/** The table's grid: the labels' measure, then each column's. */
function tableColumns(table: UiFieldTable): string {
  const measures = table.columns.map((column) => columnWidth(column.cells));
  return [columnWidth(table.label_cells), ...measures].join(' ');
}

/** What each row of a table does, in one place, that of the row the cursor is on shown: the room is that of the
 * longest, so that nothing moves with the cursor. */
export function RowRemarks({ table, cursor }: { table: UiFieldTable; cursor: UiTargetId | null }) {
  return (
    <div class="row-remarks">
      {table.rows.map((row) => (
        <div class={row.cells.some((cell) => cell !== null && cell.target === cursor) ? 'shown' : ''}>{row.remark}</div>
      ))}
    </div>
  );
}

export function FieldTable({ table, cursor }: { table: UiFieldTable; cursor: UiTargetId | null }) {
  return (
    <div
      class="field-table box"
      style={{ '--table-columns': tableColumns(table), ...gaugeTextCells(table.gauge_text) }}
    >
      <div class="table-row heading">
        <span class="cell" />
        {table.columns.map((column) => (
          <span class="cell">{column.title}</span>
        ))}
      </div>
      {table.rows.map((row) => (
        <div class={row.is_idle ? 'table-row idle' : 'table-row'}>
          <span class="cell label">{row.label}</span>
          {row.cells.map((cell) =>
            cell === null ? (
              <span class="cell" />
            ) : (
              <span
                class={cell.target === cursor ? `cell field-cell ${CURSOR}` : 'cell field-cell'}
                data-target={cell.target}
              >
                <Value field={cell} />
              </span>
            ),
          )}
        </div>
      ))}
    </div>
  );
}
