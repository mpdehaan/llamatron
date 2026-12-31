// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
// One field on the glass, a row of its box: its label at the left, then the value as its control draws it, every value of
// a box starting at one left edge, with where a value from above comes from; and at the right, in one place down the box,
// the marks beside it: a value from above, a locked row, a choice whose picker opens on it. A line of two fields has a
// cell for each, its value and its picker's mark, the cursor's lit and outlined, a longer second value cut with "…", and the
// source once at the line's end. The first field of a group is drawn under the group's heading, a blank line above it.
// The numbers beside a box's gauges end at one edge, and their units start at one beside it.
// The level of an audio input is a row of segments like a gauge's, which the lights light.
// Text of several lines is in a box of the glass's characters of its own size, scrolling inside it where it has more
// lines than the box shows. A button among the fields, such as a plugin effect's Open or a pattern's Words, is drawn as
// every button of a bar is, ringed where the cursor is.
// The heading of a box may have a switch, and the fields that a switch turns off are gray.
// A row of steps is a drawing across the whole box.
import { CURSOR, GREYED } from '../classNames';
import {
  type UiBarButton,
  type UiDragDescription,
  type UiFieldControl,
  UiFieldControlKinds,
  type UiFieldDescription,
  type UiTargetId,
} from '../generated/descriptions';
import { ICON_DRAWINGS, ICONS, Icon } from '../icons';
import { ACROSS, LANDING_BAR, dragMarks, landingBeside } from './dragMarks';
import { ButtonBar, buttonClass } from './ButtonBar';
import { Drawing, columnsOf } from './Drawing';
import { Gauge } from './Gauge';
import { ScrollBox } from './ScrollBox';
import { COLUMN_HEADING, FIELD } from './scrolling';
import { Toggle } from './Toggle';

/** The class of a text area's lines, inside the box that scrolls them. */
export const TEXT_LINES = 'text-lines';
/** The class of the box around a row of steps. */
const STEPS = 'field-steps';
/** The class of the bar of an audio input's level, and the attribute that names which input it shows, by which the
 * lights find it. */
const LEVEL = 'level';
export const INPUT_LEVEL_ATTRIBUTE = 'data-input-level';

export function Value({ field }: { field: UiFieldDescription }) {
  const control: UiFieldControl = field.control;
  switch (control.kind) {
    case UiFieldControlKinds.Gauge:
      return (
        <>
          <Gauge target={field.target} from={control.lit_from} to={control.lit_to} zero={control.zero_at} />
          <span class="gauge-text" title={field.value_text}>
            <span>{control.number}</span>
            <span class="unit">{control.unit}</span>
          </span>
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
    // Each is drawn across its box by the row, with no label beside it.
    case UiFieldControlKinds.Button:
    case UiFieldControlKinds.PromptButton:
    case UiFieldControlKinds.Steps:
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
export function PickerMark({ field }: { field: UiFieldDescription }) {
  return field.control.kind === UiFieldControlKinds.Choice && <span class="picker-mark" />;
}

/** A button among a column's fields, by its target, with the cursor on it or not. */
function FieldButton({ button, target, isCursor }: { button: UiBarButton; target: UiTargetId; isCursor: boolean }) {
  return (
    <ButtonBar buttons={[button]} cursor={isCursor ? button.action : null} targets={{ [button.action]: target }} />
  );
}

/** A field shown as a button with its label on it, its value under the pointer. */
function PromptButton({ field, isCursor }: { field: UiFieldDescription; isCursor: boolean }) {
  if (field.control.kind !== UiFieldControlKinds.PromptButton) {
    return null;
  }
  const { icon, availability } = field.control;
  return (
    <span class={buttonClass({ availability, isCursor })} data-target={field.target} title={field.value_text}>
      {icon && <Icon icon={ICON_DRAWINGS[icon]} />}
      <span class="button-word">{field.label}</span>
    </span>
  );
}

/** What follows a field's label: its value and its marks. */
function FieldValue({ field }: { field: UiFieldDescription }) {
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

export function ColumnHeading({ heading }: { heading: string }) {
  return (
    <div class={COLUMN_HEADING}>
      <span>{heading}</span>
    </div>
  );
}

type UiFieldShown = { field: UiFieldDescription; cursor: UiTargetId | null };

/** The heading of a box that a switch turns on and off, which is a place of the cursor as a field's row is. */
export function SwitchedHeading({ field, cursor }: UiFieldShown) {
  const marks = [field.target === cursor && CURSOR, field.has_no_effect && GREYED].filter(Boolean);
  return (
    <div class={[COLUMN_HEADING, ...marks].join(' ')} data-target={field.target}>
      <span>{field.label}</span>
      <Value field={field} />
    </div>
  );
}

/** What is over the first field of a group: its heading under a blank line; nothing over any other field. */
function LinesAbove({ field }: { field: UiFieldDescription }) {
  return (
    field.heading_above !== undefined && (
      <>
        <div class="column-blank" />
        <ColumnHeading heading={field.heading_above} />
      </>
    )
  );
}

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
  if (field.control.kind === UiFieldControlKinds.PromptButton) {
    return <PromptButton field={field} isCursor={isCursor} />;
  }
  if (field.control.kind === UiFieldControlKinds.Steps) {
    const { steps } = field.control;
    const classes = field.has_no_effect ? `${STEPS} ${GREYED}` : STEPS;
    return (
      <div class={classes} style={{ '--steps-columns': columnsOf(steps.drawing) }}>
        <Drawing shown={steps} cursor={cursor} />
      </div>
    );
  }
  const ownMarks = [isCursor && CURSOR, field.has_no_effect && GREYED];
  const marks = [...ownMarks, ...dragMarks(field.target, drag)].filter(Boolean);
  const beside = landingBeside(field.target, drag);
  return (
    <>
      <LinesAbove field={field} />
      <div class={[FIELD, ...marks].join(' ')} data-target={field.target}>
        {beside !== null && <span class={`${LANDING_BAR} ${ACROSS} ${beside}`} />}
        <span class="label">{field.label}</span>
        <FieldValue field={field} />
      </div>
    </>
  );
}
