// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
// A column group's columns side by side, moving in blocks as the tracker's do (answer 1138): a column is always shown
// whole or hidden whole, never cut at the glass's edge; the run shown keeps the cursor's column, and a chevron stands
// in the glass's margin at each end that has columns past it, a click on it moving the run by one column. The run is
// fitted again whenever the page is drawn, the row's width changes or the glass's type has loaded.
import type { ComponentChildren } from 'preact';
import { useLayoutEffect, useRef } from 'preact/hooks';
import { ICONS, Icon } from '../icons';
import { COLUMN_ROW, fitColumns } from './scrolling';

export function ColumnRow({ children }: { children: ComponentChildren }) {
  const area = useRef<HTMLDivElement>(null);
  useLayoutEffect(() => {
    const row = area.current;
    if (!row) {
      return undefined;
    }
    const fit = () => {
      fitColumns(row, null);
    };
    fit();
    void document.fonts.ready.then(fit);
    const watcher = new ResizeObserver(fit);
    watcher.observe(row);
    return () => {
      watcher.disconnect();
    };
  });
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
