// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
// A column group's columns side by side, moving in blocks as the tracker's do (answer 1138): a column is always shown
// whole or hidden whole, never cut at the glass's edge; the run shown keeps the cursor's column, and a chevron stands
// in the glass's margin at each end that has columns past it, a click on it moving the run by one column.
import type { ComponentChildren } from 'preact';
import { ICONS, Icon } from '../icons';
import { COLUMN_ROW, useFittedRow } from './scrolling';

/** The column the cursor stands in, among a row's columns. */
function cursorColumn(columns: Element[]): number {
  return columns.findIndex((column) => column.querySelector('.cursor'));
}

export function ColumnRow({ children }: { children: ComponentChildren }) {
  const area = useFittedRow<HTMLDivElement>(cursorColumn);
  return (
    <div class={COLUMN_ROW}>
      <span class="chevron before" data-scroll-columns="-1">
        <Icon icon={ICONS.before} />
      </span>
      <div class="columns" ref={area}>
        {children}
      </div>
      <span class="chevron after" data-scroll-columns="1">
        <Icon icon={ICONS.after} />
      </span>
    </div>
  );
}
