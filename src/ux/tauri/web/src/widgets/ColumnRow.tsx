// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
// A column group's columns side by side, moving in blocks as the tracker's do (answer 1138): a column is always shown
// whole or hidden whole, never cut at the glass's edge; the run shown keeps the cursor's column, and a chevron stands
// in the glass's margin at each end that has columns past it, a click on it moving the run by one column. A group's style
// is a settings page's columns, each as wide as its settings, or a half or the whole of the row; or a line of fields over
// a pattern's drawing. The row is fitted again only where the description it shows or the cursor's column changes.
import type { ComponentChildren } from 'preact';
import { type UiGroupStyle, UiGroupStyleValues } from '../generated/descriptions';
import { Chevron } from './Chevron';
import { COLUMN_ROW, itemWithCursor, useFittedRow } from './scrolling';

/** The class of fields side by side in one line, in the panel's type. */
export const FIELDS_IN_LINE = 'header';

/** The class each style of group adds to a row of columns. */
const STYLE_CLASSES: Record<UiGroupStyle, string> = {
  [UiGroupStyleValues.Columns]: COLUMN_ROW,
  [UiGroupStyleValues.Halves]: `${COLUMN_ROW} halves`,
  [UiGroupStyleValues.Whole]: `${COLUMN_ROW} whole`,
  [UiGroupStyleValues.Header]: `${COLUMN_ROW} ${FIELDS_IN_LINE}`,
};

export function ColumnRow({
  children,
  style,
  shown,
}: {
  children: ComponentChildren;
  style: UiGroupStyle;
  shown: object;
}) {
  const area = useFittedRow<HTMLDivElement>(itemWithCursor, shown);
  return (
    <div class={STYLE_CLASSES[style]}>
      <Chevron end="before" />
      <div class="columns" ref={area}>
        {children}
      </div>
      <Chevron end="after" />
    </div>
  );
}
