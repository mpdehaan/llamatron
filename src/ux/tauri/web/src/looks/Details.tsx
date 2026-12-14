// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
// The details look on the glass, its caption standing above the glass beside the back arrow: first, on a page with
// views, on a line of its own at the glass's top right, the name of the view shown and the button that switches it,
// clear of all under it (1158); the object's sides and
// tabs; then the tab box, as tall as what its tab shows where the glass has the room and else scrolling up and
// down inside it, plain text arrows at its right where it holds more (answer 1126), holding what the chosen tab holds:
// a list such as a clip's patterns, sections that open and close, its column groups top to bottom from the left, and
// two blank lines under them a drawing as the terminal draws it, as a scale's keyboard; two blank lines under the tab box, the page's own buttons, drawn as its tabs
// are, such as the song page's Save and Save As. A column is a grid whose
// tracks are its measures in character cells; the page measures nothing.
import type { UiColumnDescription, UiDetailsDescription, UiTargetId } from '../generated/descriptions';
import { ButtonBar } from '../widgets/ButtonBar';
import { CharacterGrid } from '../widgets/CharacterGrid';
import { ColumnRow } from '../widgets/ColumnRow';
import { FieldRow } from '../widgets/FieldRow';
import { GlassTable } from '../widgets/GlassTable';
import { GlassTabs } from '../widgets/GlassTabs';
import { ScrollArrows } from '../widgets/ScrollBox';
import { Sections } from '../widgets/Sections';
import { SCROLLED_BY_ARROWS, SCROLL_AREA, TAB_FRAME, useCursorInView, useOverflowMark } from '../widgets/scrolling';

function Column({ column, cursor }: { column: UiColumnDescription; cursor: UiTargetId | null }) {
  const cells = { '--label-cells': column.measure.label_cells, '--value-cells': column.measure.value_cells };
  const field = (each: UiColumnDescription['fields'][number]) => <FieldRow field={each} isCursor={each.target === cursor} />;
  const above = column.fields_above_heading;
  return (
    <div class="column" style={cells}>
      {Array.from({ length: column.blank_lines_above }, () => (
        <div class="column-blank" />
      ))}
      {column.fields.slice(0, above).map(field)}
      {column.heading !== null && <div class="column-heading">{column.heading}</div>}
      {column.fields.slice(above).map(field)}
    </div>
  );
}

export function Details({ details }: { details: UiDetailsDescription }) {
  const box = useCursorInView(details.cursor);
  const frame = useOverflowMark();
  const isDrawingAlone = details.grid !== null && details.sections.length === 0;
  const kind = isDrawingAlone ? 'tab-box drawing' : `${SCROLL_AREA} tab-box`;
  return (
    <div class="details">
      {details.view_switch && <div class="caption" />}
      {details.view_switch && (
        <div class="view-switch">
          <span class="view-name">{details.view_switch.view}</span>
          <ButtonBar buttons={[details.view_switch.button]} />
        </div>
      )}
      {details.sides.length > 0 && <GlassTabs labels={details.sides} kind="sides" cursor={details.cursor} />}
      {details.tabs.length > 0 && <GlassTabs labels={details.tabs} kind="tabs" cursor={details.cursor} />}
      <div class={`${TAB_FRAME} ${SCROLLED_BY_ARROWS}`} ref={frame}>
        <div class={kind} ref={box}>
          {details.list && <GlassTable list={details.list} cursor={details.cursor} />}
          {details.sections.length > 0 && <Sections sections={details.sections} cursor={details.cursor} />}
          {details.groups.map((group) => (
            <ColumnRow>
              {group.columns.map((column) => (
                <Column column={column} cursor={details.cursor} />
              ))}
            </ColumnRow>
          ))}
          {details.grid && <CharacterGrid grid={details.grid} />}
        </div>
        <ScrollArrows />
      </div>
      {details.buttons.length > 0 && (
        <div class="page-buttons">
          <ButtonBar buttons={details.buttons} />
        </div>
      )}
    </div>
  );
}
