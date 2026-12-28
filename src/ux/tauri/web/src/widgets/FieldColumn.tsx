// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
// A column of fields, in a box of its own or in none: its heading, its fields, and the info text at its foot, with the
// marks of the drag under way on its rows; drawn one way wherever a column is, in a tab's box, above the tabs, or in a
// tile that shows its tab's settings.
import { memo } from 'preact/compat';
import {
  type UiColumnDescription,
  UiColumnFrameValues,
  type UiDragDescription,
  UiDragLookKinds,
  type UiFieldDescription,
  type UiTargetId,
} from '../generated/descriptions';
import { ColumnHeading, FieldRow } from './FieldRow';
import { gaugeTextCells } from './Gauge';
import { InfoRow } from './InfoRow';

/** A column of fields, in a box of its own or in none, as over a pattern's drawing; and the drag under way that touches
 * it. */
type UiColumnShown = {
  column: UiColumnDescription;
  cursor: UiTargetId | null;
  isBoxed: boolean;
  drag: UiDragDescription | null;
};

/** The targets of the fields of columns. */
export function targetsOf(columns: UiColumnDescription[]): UiTargetId[] {
  return columns.flatMap((column) => column.fields.map((field) => field.target));
}

/** Whether a drag moves a slot of settings whole, as an effect's, whose tile is marked, and not a row of one, as a
 * tab's item. */
function isOfSlots(drag: UiDragDescription | null): boolean {
  return drag?.look.kind === UiDragLookKinds.NamedBox;
}

/** A column with the marks of the drag under way on its rows, where the drag moves rows. */
function Column({ column, cursor, isBoxed, drag }: UiColumnShown) {
  const { label_cells: label, value_cells: value, gauge_text: gaugeText, pair } = column.measure;
  const cells = {
    '--label-cells': label,
    '--value-cells': value,
    ...gaugeTextCells(gaugeText),
    '--blank-lines': column.blank_lines_above,
  };
  const pairCells = pair && { '--first-cells': pair.first_cells, '--second-cells': pair.second_cells };
  const spanned = column.info && { '--spanned-boxes': column.info.spanned_boxes };
  const isItems = column.frame === UiColumnFrameValues.Items;
  const rowDrag = isOfSlots(drag) ? null : drag;
  const field = (each: UiFieldDescription) => <FieldRow field={each} cursor={cursor} drag={rowDrag} />;
  const { heading, detail_headings: details } = column;
  const classes = ['column', pair && 'with-pairs', isBoxed && 'box', isItems && 'items'].filter(Boolean);
  return (
    <div class={classes.join(' ')} style={{ ...cells, ...pairCells, ...spanned }}>
      {heading !== null && <ColumnHeading heading={heading} details={details} />}
      {column.fields.map(field)}
      {column.info && <InfoRow text={column.info.text} />}
    </div>
  );
}

/** A column drawn again only where its description is another than the one drawn or the cursor enters, moves in or
 * leaves it. */
export const ShownColumn = memo(Column);

/** The cursor as a column takes it: none where it is on none of its fields. */
export function cursorIn(column: UiColumnDescription, cursor: UiTargetId | null): UiTargetId | null {
  const isInside = column.fields.some((field) => field.target === cursor || field.second?.field?.target === cursor);
  return isInside ? cursor : null;
}
