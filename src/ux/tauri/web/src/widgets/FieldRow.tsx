// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
// One field on the glass, a row of its column's grid: the cursor's mark, the label, the value as its control draws it
// with where a value from above comes from, and then the marks beside it: a value from above, a locked row, a choice
// whose picker opens on it. Text of several lines stands in a box of the glass's characters of its own size, scrolling
// inside it where it holds more lines than the box shows.
import { CURSOR } from '../classNames';
import { type UiFieldControl, UiFieldControlKinds, type UiFieldDescription } from '../generated/descriptions';
import { ICONS, Icon } from '../icons';
import { Gauge } from './Gauge';
import { ScrollBox } from './ScrollBox';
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

export function FieldRow({ field, isCursor }: { field: UiFieldDescription; isCursor: boolean }) {
  const hasPicker = field.control.kind === UiFieldControlKinds.Choice;
  return (
    <>
      <div class={isCursor ? `field ${CURSOR}` : 'field'} data-target={field.target}>
        <span class="cursor-mark" />
        <span class="label">{field.label}</span>
        <span class="value">
          <Value field={field} />
          {field.source_text !== null && <span>{field.source_text}</span>}
        </span>
        <span class="marks">
          {field.source_text !== null && <Icon icon={ICONS.fromAbove} />}
          {field.is_locked && <Icon icon={ICONS.locked} />}
          {hasPicker && <span class="picker-mark" />}
        </span>
      </div>
      {field.remark !== undefined && <div class="field-remark">{field.remark}</div>}
    </>
  );
}
