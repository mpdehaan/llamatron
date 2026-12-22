// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
// A table of fields on the glass, as the Mod Matrix's lanes: a heading row, each column as wide as its measure in
// character cells; each row under its label, a field in each cell it has one in, the cursor's cell inverted and its
// row marked; and under the table, dim, what the cursor's row does.
import { CURSOR } from '../classNames';
import type { UiFieldTable, UiTargetId } from '../generated/descriptions';
import { columnWidth } from './columnWidth';
import { Value } from './FieldRow';

/** The table's grid: the cursor's mark, the labels' measure, then each column's. */
function tableColumns(table: UiFieldTable): string {
  const measures = table.columns.map((column) => columnWidth(column.cells));
  return ['var(--cursor-mark-width)', columnWidth(table.label_cells), ...measures].join(' ');
}

export function FieldTable({ table, cursor }: { table: UiFieldTable; cursor: UiTargetId | null }) {
  const holdsCursor = (row: UiFieldTable['rows'][number]) =>
    row.cells.some((cell) => cell !== null && cell.target === cursor);
  const remark = table.rows.find(holdsCursor)?.remark ?? null;
  return (
    <div class="field-table" style={{ '--table-columns': tableColumns(table) }}>
      <div class="table-row heading">
        <span class="cursor-mark" />
        <span class="cell" />
        {table.columns.map((column) => (
          <span class="cell">{column.title}</span>
        ))}
      </div>
      {table.rows.map((row) => (
        <div class={holdsCursor(row) ? 'table-row holds-cursor' : 'table-row'}>
          <span class="cursor-mark" />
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
      <div class="table-remark">{remark ?? ''}</div>
    </div>
  );
}
