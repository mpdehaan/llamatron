// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
// One field on the glass, a row of its box: its label at the left, then the value as its control draws it, every value of
// a box starting at one left edge, with where a value from above comes from; and at the right, in one place down the box,
// the marks beside it: a value from above, a locked row, a value loading, a choice whose picker opens on it. A line of two fields has a
// cell for each, its value and its picker's mark, the cursor's inverted, a longer second value cut with "…", and the
// source once at the line's end. The first field of a group is drawn under the group's heading, where it has one, a blank line above it.
// The level of an audio input is a row of segments like a gauge's, which the lights light.
// Text of several lines is in a box of the glass's characters of its own size, scrolling inside it where it has more
// lines than the box shows. Text a setting declares under its value is under it on as many lines as it takes. A button
// among the fields, such as a plugin effect's Open, is drawn as every button of a bar is, ringed where the cursor is.
import { CURSOR } from '../classNames';
import {
  type UiBarButton,
  type UiDetailHeadings,
  type UiDragDescription,
  type UiFieldControl,
  UiFieldControlKinds,
  type UiFieldDescription,
  type UiTargetId,
} from '../generated/descriptions';
import { ICONS, Icon } from '../icons';
import { ACROSS, LANDING_BAR, dragMarks, landingBeside } from './dragMarks';
import { ButtonBar } from './ButtonBar';
import { Gauge } from './Gauge';
import { ScrollBox } from './ScrollBox';
import { COLUMN_HEADING, FIELD, FIELD_REMARK } from './scrolling';
import { Toggle } from './Toggle';

/** The class of a text area's lines, inside the box that scrolls them. */
export const TEXT_LINES = 'text-lines';
/** The class of the bar of an audio input's level, and the attribute that names which input it shows, by which the
 * lights find it. */
const LEVEL = 'level';
export const INPUT_LEVEL_ATTRIBUTE = 'data-input-level';
/** The class of the mark that turns after a value while it loads. */
const LOADING_MARK = 'loading-mark';

export function Value({ field }: { field: UiFieldDescription }) {
  const control: UiFieldControl = field.control;
  switch (control.kind) {
    case UiFieldControlKinds.Gauge:
      return (
        <>
          <Gauge target={field.target} from={control.lit_from} to={control.lit_to} zero={control.zero_at} />
          <ValueText field={field} />
        </>
      );
    case UiFieldControlKinds.Level:
      return <span class={LEVEL} {...{ [INPUT_LEVEL_ATTRIBUTE]: control.input }} />;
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
      return <ValueText field={field} />;
    case UiFieldControlKinds.Button:
      return null;
  }
}

/** A value's text, cut where the glass has too little room for its box, its whole then under the pointer. */
function ValueText({ field }: { field: UiFieldDescription }) {
  return <span title={field.value_text}>{field.value_text}</span>;
}

/** Where a value from above comes from, cut before the value is, its whole then under the pointer. */
function Source({ field }: { field: UiFieldDescription }) {
  return (
    field.source_text !== null && (
      <span class="source" title={field.source_text}>
        {field.source_text}
      </span>
    )
  );
}

/** The mark of a value from above, a locked field's, and the turning mark of a value loading. */
function SourceMarks({ field }: { field: UiFieldDescription }) {
  return (
    <>
      {field.source_text !== null && <Icon icon={ICONS.fromAbove} />}
      {field.is_locked && <Icon icon={ICONS.locked} />}
      {field.is_loading === true && <span class={LOADING_MARK} />}
    </>
  );
}

/** The mark of a field whose picker opens on it. */
function PickerMark({ field }: { field: UiFieldDescription }) {
  return field.control.kind === UiFieldControlKinds.Choice && <span class="picker-mark" />;
}

/** A button among a column's fields, by its target, with the cursor on it or not. */
function FieldButton({ button, target, isCursor }: { button: UiBarButton; target: UiTargetId; isCursor: boolean }) {
  return (
    <ButtonBar buttons={[button]} cursor={isCursor ? button.action : null} targets={{ [button.action]: target }} />
  );
}

/** One field of a line of two: its value, cut where it is longer than its cell, its whole then under the pointer, and
 * its picker's mark. */
function PairCell({ field, cursor }: { field: UiFieldDescription; cursor: UiTargetId | null }) {
  return (
    <span class={field.target === cursor ? `field-cell ${CURSOR}` : 'field-cell'} data-target={field.target}>
      <span class="cell-text">
        <Value field={field} />
      </span>
      <PickerMark field={field} />
    </span>
  );
}

/** What follows a field's label: a line of two's cells and source; else its value and its marks. */
function FieldValues({ field, cursor }: UiFieldShown) {
  if (field.second === undefined) {
    return (
      <span class="value">
        <Value field={field} />
        <Source field={field} />
        <span class="marks">
          <SourceMarks field={field} />
          <PickerMark field={field} />
        </span>
      </span>
    );
  }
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

/** Blank lines of a box, over a field apart from those before it. */
function BlankLines({ count }: { count: number }) {
  return (
    <>
      {Array.from({ length: count }, () => (
        <div class="column-blank" />
      ))}
    </>
  );
}

/** A heading, those beside it over a list whose rows show a gauge and a text beside their names, and the field a press
 * on the heading takes, where it takes one. */
type UiHeadingShown = {
  heading: string;
  details?: UiDetailHeadings | undefined;
  target?: UiTargetId | undefined;
};

/** A heading over the fields of a box, or over a group of them; over a list whose rows show a gauge and a text beside
 * their names, those of the gauge and of the text too, each at the place where what it is over starts. */
export function ColumnHeading({ heading, details, target }: UiHeadingShown) {
  return (
    <div class={details ? `${COLUMN_HEADING} with-details` : COLUMN_HEADING} data-press-target={target}>
      <span>{heading}</span>
      {details && (
        <>
          <span>{details.gauge}</span>
          <span>{details.text}</span>
        </>
      )}
    </div>
  );
}

/** The blank line above a group of a box's fields. */
const LINES_ABOVE_GROUP = 1;

/** A field, and where the page's cursor is. */
type UiFieldShown = { field: UiFieldDescription; cursor: UiTargetId | null };

/** What is over the first field of a group: its heading under a blank line, or a blank line alone; nothing over any
 * other field. */
function LinesAbove({ field }: { field: UiFieldDescription }) {
  return (
    <>
      {(field.heading_above !== undefined || field.is_blank_above) && <BlankLines count={LINES_ABOVE_GROUP} />}
      {field.heading_above !== undefined && <ColumnHeading heading={field.heading_above} />}
    </>
  );
}

/** A field's row, with the marks of the drag under way where the row is moved by itself, as an item of a tab's is. */
export function FieldRow({ field, cursor, drag = null }: UiFieldShown & { drag?: UiDragDescription | null }) {
  const isCursor = field.target === cursor;
  if (field.control.kind === UiFieldControlKinds.Button) {
    return (
      <>
        <LinesAbove field={field} />
        <FieldButton button={field.control.button} target={field.target} isCursor={isCursor} />
      </>
    );
  }
  const isPair = field.second !== undefined;
  const marks = [!isPair && isCursor && CURSOR, ...dragMarks(field.target, drag)].filter(Boolean);
  const beside = landingBeside(field.target, drag);
  // Each cell of a line of two is a place of its own, its label the first's.
  const place = isPair ? undefined : field.target;
  return (
    <>
      <LinesAbove field={field} />
      <div class={[FIELD, ...marks].join(' ')} data-target={place}>
        {beside !== null && <span class={`${LANDING_BAR} ${ACROSS} ${beside}`} />}
        <span class="label" data-target={isPair ? field.target : undefined}>
          {field.label}
        </span>
        <FieldValues field={field} cursor={cursor} />
      </div>
      {field.remark !== undefined && <div class={FIELD_REMARK}>{field.remark}</div>}
    </>
  );
}
