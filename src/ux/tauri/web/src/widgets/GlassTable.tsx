// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
// A list drawn as one table on the glass, as an LCD shows a table: a heading row where the columns have titles,
// aligned columns each as wide as its measure in character cells and no wider, the one gap between columns, rows that
// touch, the cursor's row inverted with its mark, the chosen row's dot where the cursor is elsewhere, each row's light,
// each row's picture at the table's right edge, the table then as wide as its room, and the row that adds an item. Where the list shows a fixed number of rows, they stand in a box that scrolls, a blank
// line at its top inside, under its title, which stands flush with the box's left edge with a blank line under it. A
// column whose heading says so has a line at its left, as a settings page's column has, each such column after the
// first further from the column before it (3105).
import type { UiListDescription, UiListHeading, UiListRow, UiTargetId } from '../generated/descriptions';
import { ICON_DRAWINGS, Icon } from '../icons';
import { Light } from './Light';
import { ScrollBox } from './ScrollBox';

/** How a column's left edge stands: plain; with a line; or with a line further from a column with a line before it. */
const RULES = { plain: 'plain', ruled: 'ruled', spaced: 'spaced' } as const;
type Rule = (typeof RULES)[keyof typeof RULES];

/** Each rule's cells' class, and the room it adds to its column's measure: the line and the gap after it, and the
 * space before the line. */
const RULE_CLASSES: Record<Rule, string> = {
  [RULES.plain]: 'cell',
  [RULES.ruled]: 'cell ruled',
  [RULES.spaced]: 'cell ruled spaced',
};
const RULE_ROOMS: Record<Rule, string[]> = {
  [RULES.plain]: [],
  [RULES.ruled]: ['var(--ruled-column-room)'],
  [RULES.spaced]: ['var(--ruled-column-room)', 'var(--ruled-column-space)'],
};

/** Each column's rule: a ruled column after the first spaced. */
function rules(headings: UiListHeading[]): Rule[] {
  const firstRuled = headings.findIndex((heading) => heading.is_ruled);
  return headings.map((heading, at) => {
    if (!heading.is_ruled) {
      return RULES.plain;
    }
    return at === firstRuled ? RULES.ruled : RULES.spaced;
  });
}

function Row({
  row,
  cursor,
  chosen,
  edges,
}: {
  row: UiListRow;
  cursor: UiTargetId | null;
  chosen: UiTargetId | null;
  edges: Rule[];
}) {
  const marks = [
    row.target === cursor && 'cursor',
    row.target === chosen && 'chosen',
    row.is_new_item && 'new-item',
  ].filter(Boolean);
  return (
    <div class={['table-row', ...marks].join(' ')} data-target={row.target}>
      <span class="cursor-mark" />
      {row.cells.map((cell, at) => (
        <span class={RULE_CLASSES[edges[at] ?? RULES.plain]}>{cell}</span>
      ))}
      {row.light !== null && <Light light={row.light} />}
      {row.icon !== null && (
        <span class="row-icon">
          <Icon icon={ICON_DRAWINGS[row.icon]} />
        </span>
      )}
    </div>
  );
}

/** The table's columns as its rows' grid: the cursor's mark, each column's measure in cells, rounded up to a whole
 * pixel, so that a text of as many characters in the numbers' type, whose letters the browser places a hair wider than
 * the glass's, still fits whole, with the room of its line where it has one; the lights where a row has one; and the
 * pictures where a row has one, in the room left over, each at its right. */
function columns(list: UiListDescription, edges: Rule[]): string {
  const measures = list.headings.map((heading, at) => {
    const room = [`round(up, ${heading.cells} * var(--glass-cell), 1px)`, ...RULE_ROOMS[edges[at] ?? RULES.plain]];
    return `calc(${room.join(' + ')})`;
  });
  const lights = list.rows.some((row) => row.light !== null) ? ['var(--light-size)'] : [];
  const icons = hasIcons(list) ? ['minmax(var(--icon-size), 1fr)'] : [];
  return ['var(--cursor-mark-width)', ...measures, ...lights, ...icons].join(' ');
}

function hasIcons(list: UiListDescription): boolean {
  return list.rows.some((row) => row.icon !== null);
}

export function GlassTable({ list, cursor }: { list: UiListDescription; cursor: UiTargetId | null }) {
  const hasHeadings = list.headings.some((heading) => heading.title !== '');
  const edges = rules(list.headings);
  const rows = list.rows.map((row) => <Row row={row} cursor={cursor} chosen={list.chosen} edges={edges} />);
  const isBoxed = list.shown_rows !== null;
  return (
    <div class={hasIcons(list) ? 'table with-icons' : 'table'} style={{ '--table-columns': columns(list, edges) }}>
      {hasHeadings && isBoxed && (
        <div class="box-title">
          {list.headings.map((heading) => (
            <span>{heading.title}</span>
          ))}
        </div>
      )}
      {hasHeadings && !isBoxed && (
        <div class="table-row heading">
          <span class="cursor-mark" />
          {list.headings.map((heading, at) => (
            <span class={RULE_CLASSES[edges[at] ?? RULES.plain]}>{heading.title}</span>
          ))}
        </div>
      )}
      {list.shown_rows === null ? (
        rows
      ) : (
        <ScrollBox rows={list.shown_rows} cursor={cursor}>
          {rows}
        </ScrollBox>
      )}
    </div>
  );
}
