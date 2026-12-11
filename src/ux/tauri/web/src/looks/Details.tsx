// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
// The details look on the glass: the list the page shows above its tabs, such as a clip's patterns; an object's sides
// and tabs; then the tab box, as tall as the object's tallest tab, holding the chosen tab's column groups top to
// bottom. A column is a grid whose tracks are its measures in character cells; the page measures nothing.
import type { ColumnDescription, DetailsDescription, TargetId } from '../generated/descriptions';
import { FieldRow } from '../widgets/FieldRow';
import { GlassTable } from '../widgets/GlassTable';
import { GlassTabs } from '../widgets/GlassTabs';

function Column({ column, cursor }: { column: ColumnDescription; cursor: TargetId | null }) {
  const cells = { '--label-cells': column.measure.label_cells, '--value-cells': column.measure.value_cells };
  return (
    <div class="column" style={cells}>
      {column.heading !== null && <div class="column-heading">{column.heading}</div>}
      {column.fields.map((field) => (
        <FieldRow field={field} isCursor={field.target === cursor} />
      ))}
    </div>
  );
}

export function Details({ details }: { details: DetailsDescription }) {
  return (
    <div class="details">
      {details.list && <GlassTable list={details.list} cursor={details.cursor} />}
      {details.sides.length > 0 && <GlassTabs labels={details.sides} kind="sides" cursor={details.cursor} />}
      <GlassTabs labels={details.tabs} kind="tabs" cursor={details.cursor} />
      <div class="tab-box" style={{ '--tab-rows': details.tab_box.rows }}>
        {details.groups.map((group) => (
          <div class="column-group">
            {group.columns.map((column) => (
              <Column column={column} cursor={details.cursor} />
            ))}
          </div>
        ))}
      </div>
    </div>
  );
}
