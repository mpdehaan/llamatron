// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
// A column of fields, in a box of its own or in none: its heading, its fields, with the marks of the drag under way on
// its rows, and at their right the graph of its ramps, where it has one; drawn one way wherever a column is, in a tab's
// box, above the tabs, or in a tile that shows its tab's settings.
import { memo } from 'preact/compat';
import {
  type UiColumnDescription,
  type UiDragDescription,
  UiDragLookKinds,
  type UiFieldDescription,
  type UiTargetId,
} from '../generated/descriptions';
import { ColumnHeading, FieldRow, SwitchedHeading } from './FieldRow';
import { gaugeTextCells } from './Gauge';
import { RampGraph } from './RampGraph';

/** The class of a column that only takes the room of what another choice shows there. */
export const EMPTY_PLACE = 'empty-place';

/** A column of fields, in a box of its own or in none, as over a pattern's drawing; and the drag under way that touches
 * it. */
type UiColumnShown = {
  column: UiColumnDescription;
  cursor: UiTargetId | null;
  isBoxed: boolean;
  drag: UiDragDescription | null;
};

/** The targets of the fields of columns, each with the switch in its heading, where it has one. */
export function targetsOf(columns: UiColumnDescription[]): UiTargetId[] {
  return columns
    .flatMap((column) => [...(column.switch ? [column.switch] : []), ...column.fields])
    .map((field) => field.target);
}

/** Whether a drag moves a slot of settings whole, as an effect's, whose tile is marked, and not a row of one. */
function isOfSlots(drag: UiDragDescription | null): boolean {
  return drag?.look.kind === UiDragLookKinds.NamedBox;
}

/** A column with the marks of the drag under way on its rows, where the drag moves rows. */
function Column({ column, cursor, isBoxed, drag }: UiColumnShown) {
  const {
    label_cells: label,
    value_cells: value,
    least_value_cells: leastValue,
    gauge_text: gaugeText,
  } = column.measure;
  const cells = {
    '--label-cells': label,
    '--value-cells': value,
    '--least-value-cells': leastValue,
    ...gaugeTextCells(gaugeText),
  };
  const rowDrag = isOfSlots(drag) ? null : drag;
  const field = (each: UiFieldDescription) => <FieldRow field={each} cursor={cursor} drag={rowDrag} />;
  const { heading, graph, switch: turnedOnBy } = column;
  const shownHeading = turnedOnBy ? (
    <SwitchedHeading field={turnedOnBy} cursor={cursor} />
  ) : (
    heading !== null && <ColumnHeading heading={heading} />
  );
  if (graph !== undefined) {
    return (
      <div class="graphed-column box" style={cells}>
        {shownHeading}
        <div class="settings-and-graph">
          <div class="column">{column.fields.map(field)}</div>
          <RampGraph picture={graph} isGreyed={column.fields.every((each) => each.has_no_effect)} />
        </div>
      </div>
    );
  }
  const isEmptyPlace = column.fields.length === 0 && column.blank_lines > 0;
  const classes = ['column', isBoxed && 'box', isEmptyPlace && EMPTY_PLACE].filter(Boolean);
  return (
    <div class={classes.join(' ')} style={cells}>
      {shownHeading}
      {column.fields.map(field)}
      {column.blank_lines > 0 && <div class="blank-lines" style={{ '--lines': column.blank_lines }} />}
    </div>
  );
}

/** A column drawn again only where its description is another than the one drawn or the cursor enters, moves in or
 * leaves it. */
export const ShownColumn = memo(Column);

/** The cursor as a column takes it: none where it is on none of its fields. */
export function cursorIn(column: UiColumnDescription, cursor: UiTargetId | null): UiTargetId | null {
  return cursor !== null && targetsOf([column]).includes(cursor) ? cursor : null;
}
