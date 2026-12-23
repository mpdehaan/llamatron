// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
// One field on the glass, a row of its column's grid: the cursor's mark, the label, the value as its control draws it
// with where a value from above comes from, and then the marks beside it: a value from above, a locked row, a choice
// whose picker opens on it. A line of two fields has a cell for each, its value and its picker's mark, the cursor's
// inverted, a longer second value cut with "…", and the source once at the line's end; in a column that has such lines
// every field's marks are after its value. The first field of a group is drawn under the group's heading, a blank line
// above it. Text of several lines is in a box of the glass's characters of its own size, scrolling inside it where it
// has more lines than the box shows.
import { CURSOR } from '../classNames';
import {
  type UiFieldControl,
  UiFieldControlKinds,
  type UiFieldDescription,
  type UiTargetId,
} from '../generated/descriptions';
import { ICONS, Icon } from '../icons';
import { Gauge } from './Gauge';
import { ScrollBox } from './ScrollBox';
import { COLUMN_HEADING, FIELD, FIELD_REMARK } from './scrolling';
import { Toggle } from './Toggle';

/** The class of a text area's lines, inside the box that scrolls them. */
export const TEXT_LINES = 'text-lines';

export function Value({ field }: { field: UiFieldDescription }) {
  const control: UiFieldControl = field.control;
  switch (control.kind) {
    case UiFieldControlKinds.Gauge:
      return (
        <>
          <Gauge target={field.target} lit={control.lit} />
          {field.value_text}
        </>
      );
    case UiFieldControlKinds.Toggle:
      return <Toggle isOn={control.is_on} />;
    case UiFieldControlKinds.TextArea:
      return (
        <span class="text-area" style={{ '--area-columns': control.columns }}>
          <ScrollBox rows={control.rows} cursor={null}>
            <span class={TEXT_LINES}>{field.value_text}</span>
          </ScrollBox>
        </span>
      );
    case UiFieldControlKinds.Stepped:
    case UiFieldControlKinds.Choice:
    case UiFieldControlKinds.Typed:
    case UiFieldControlKinds.Prompted:
    case UiFieldControlKinds.OwnEditor:
    case UiFieldControlKinds.MultiPicker:
    case UiFieldControlKinds.Fixed:
      return <>{field.value_text}</>;
  }
}

/** Where a value from above comes from. */
function Source({ field }: { field: UiFieldDescription }) {
  return field.source_text !== null && <span>{field.source_text}</span>;
}

/** The mark of a value from above, and a locked field's. */
function SourceMarks({ field }: { field: UiFieldDescription }) {
  return (
    <>
      {field.source_text !== null && <Icon icon={ICONS.fromAbove} />}
      {field.is_locked && <Icon icon={ICONS.locked} />}
    </>
  );
}

/** The mark of a field whose picker opens on it. */
function PickerMark({ field }: { field: UiFieldDescription }) {
  return field.control.kind === UiFieldControlKinds.Choice && <span class="picker-mark" />;
}

/** One field of a line of two: its value, cut where it is longer than its cell, its whole then under the pointer, and
 * its picker's mark. */
function PairCell({ field, cursor }: { field: UiFieldDescription; cursor: UiTargetId | null }) {
  return (
    <span class={field.target === cursor ? `field-cell ${CURSOR}` : 'field-cell'} data-target={field.target}>
      <span class="cell-text" title={field.value_text}>
        <Value field={field} />
      </span>
      <PickerMark field={field} />
    </span>
  );
}

/** What stands after a field's label: a line of two's cells and source; else its value and its marks, which in a column
 * with lines of two stand right after it. */
function FieldValues({ field, cursor, isInPairs }: UiFieldShown) {
  if (field.second !== undefined) {
    const second = field.second.field;
    return (
      <span class="value pair">
        <PairCell field={field} cursor={cursor} />
        {second === null ? <span /> : <PairCell field={second} cursor={cursor} />}
        <Source field={field} />
        <SourceMarks field={field} />
      </span>
    );
  }
  const values = (
    <>
      <Value field={field} />
      <Source field={field} />
    </>
  );
  const marks = (
    <>
      <SourceMarks field={field} />
      <PickerMark field={field} />
    </>
  );
  if (isInPairs) {
    return (
      <span class="value">
        {values}
        {marks}
      </span>
    );
  }
  return (
    <>
      <span class="value">{values}</span>
      <span class="marks">{marks}</span>
    </>
  );
}

/** Blank lines of a column. */
export function BlankLines({ count }: { count: number }) {
  return (
    <>
      {Array.from({ length: count }, () => (
        <div class="column-blank" />
      ))}
    </>
  );
}

/** A heading over the fields of a column, or over a group of them. */
export function ColumnHeading({ heading }: { heading: string }) {
  return <div class={COLUMN_HEADING}>{heading}</div>;
}

/** The blank line above a heading that starts a group of a column's fields. */
const LINES_ABOVE_HEADING = 1;

/** A field, where the page's cursor is, and whether its column has lines of two fields. */
type UiFieldShown = { field: UiFieldDescription; cursor: UiTargetId | null; isInPairs: boolean };

export function FieldRow({ field, cursor, isInPairs }: UiFieldShown) {
  const isCursor = field.target === cursor;
  const isPair = field.second !== undefined;
  const hasCursorInPair = isPair && (isCursor || (cursor !== null && field.second?.field?.target === cursor));
  const marks = [!isPair && isCursor && CURSOR, hasCursorInPair && 'holds-cursor'].filter(Boolean);
  // Each cell of a line of two is a place of its own, its label the first's.
  const place = isPair ? undefined : field.target;
  return (
    <>
      <BlankLines count={field.blank_lines_above} />
      {field.heading_above !== undefined && (
        <>
          <BlankLines count={LINES_ABOVE_HEADING} />
          <ColumnHeading heading={field.heading_above} />
        </>
      )}
      <div class={[FIELD, ...marks].join(' ')} data-target={place}>
        <span class="cursor-mark" />
        <span class="label" data-target={isPair ? field.target : undefined}>
          {field.label}
        </span>
        <FieldValues field={field} cursor={cursor} isInPairs={isInPairs} />
      </div>
      {field.remark !== undefined && (
        <div class={FIELD_REMARK} title={field.remark}>
          {field.remark}
        </div>
      )}
    </>
  );
}
