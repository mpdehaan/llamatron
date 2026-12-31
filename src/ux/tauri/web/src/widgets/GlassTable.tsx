// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
// A list drawn as one table on the glass, as an LCD shows a table: a heading row where the columns have titles,
// aligned columns each as wide as its measure in character cells and no wider, the one gap between columns, rows that
// touch, the cursor's row lit and outlined with its mark, the chosen row lit with its dot, each row's light,
// each row's picture or button at the table's right edge, the table then as wide as its room, and the row that adds an
// item; a group's heading, its rows under it, its mark a target of its own; the heading over the first of a picker's
// group of rows, a line no cursor is on. A list of a page's own is in a box under its title, the box's heading, as a box
// of settings does, and scrolls in it where it shows a fixed number of rows. A column whose heading says so has a line
// at its left, as a settings page's column has, and starts a column of the table's own, further from the one before it
// (3105): such columns are side by side as a column group's are, each shown whole or hidden whole, a chevron at each end
// with more past it (3920). A row a drag touches takes its marks, and the heavy bar of a drag landing before it or after
// it is along that edge of the row.
import type {
  UiDragDescription,
  UiListDescription,
  UiListHeading,
  UiListRow,
  UiRowButton,
  UiTargetId,
} from '../generated/descriptions';
import { UiGroupStyleValues } from '../generated/descriptions';
import { CURSOR, GREYED } from '../classNames';
import { ICON_DRAWINGS, Icon } from '../icons';
import { ColumnRow } from './ColumnRow';
import { columnWidth } from './columnWidth';
import { ACROSS, LANDING_BAR, dragMarks, landingBeside } from './dragMarks';
import { Light } from './Light';
import { MarkedText } from './MarkedText';
import { ScrollBox } from './ScrollBox';

/** A cell's class. */
const CELL_CLASS = 'cell';

/** The class of a column's heading and cells: with a line at the column's left, or ending at its right as a number. */
function cellClass(heading: UiListHeading | undefined): string {
  return [CELL_CLASS, heading?.is_ruled && 'ruled', heading?.is_number && 'number'].filter(Boolean).join(' ');
}

/** The room a column with a line at its left adds to its measure: the line and the gap after it. */
const RULED_ROOM = 'var(--ruled-column-room)';
/** The gap between a table's columns, and between its own columns where it has several. */
const COLUMN_GAP = 'var(--table-gap)';
const PART_GAP = 'var(--table-part-gap)';

/** A part of a table standing as one of its columns: its headings and cells from one place to the next, and whether it
 * holds the rows' cursor marks, at the table's left, and their lights and pictures, at its right. */
interface UiTablePart {
  start: number;
  end: number;
  isFirst: boolean;
  isLast: boolean;
}

/** The table's parts: one from each heading with a line at its left to the next, the cells before the first such
 * heading their own part; the whole table one part where no heading has a line. */
function parts(headings: UiListHeading[]): UiTablePart[] {
  const starts = headings.flatMap((heading, at) => (heading.is_ruled && at > 0 ? [at] : []));
  const ends = [...starts, headings.length];
  return [0, ...starts].map((start, at) => ({
    start,
    end: ends[at] ?? headings.length,
    isFirst: at === 0,
    isLast: at === starts.length,
  }));
}

/** A row of a list. The mark at the start of a group's heading is a target of its own, so that a click on the mark folds
 * or opens the group and a click on the rest only moves the cursor there (3438 A). */
function Row({
  row,
  cursor,
  chosen,
  headings,
  part,
  drag,
}: {
  row: UiListRow;
  cursor: UiTargetId | null;
  chosen: UiTargetId | null;
  headings: UiListHeading[];
  part: UiTablePart;
  drag: UiDragDescription | null;
}) {
  const marks = [
    row.target === cursor && CURSOR,
    row.target === chosen && 'chosen',
    row.is_new_item && 'new-item',
    row.group !== null && 'group-heading',
    row.tint !== undefined && 'unavailable',
    ...dragMarks(row.target, drag),
  ].filter(Boolean);
  const beside = landingBeside(row.target, drag);
  return (
    <div class={['table-row', ...marks].join(' ')} data-target={row.target}>
      {beside !== null && <span class={`${LANDING_BAR} ${ACROSS} ${beside}`} />}
      {part.isFirst && <span class="cursor-mark" />}
      {row.cells.slice(part.start, part.end).map((cell, at) => (
        <span class={cellClass(headings[part.start + at])}>
          {part.start + at === 0 ? (
            <MarkedText text={cell} mark={row.mark?.text ?? null} target={row.mark?.target} />
          ) : (
            cell
          )}
        </span>
      ))}
      {part.isLast && row.light !== null && <Light light={row.light} />}
      {part.isLast && row.icon !== null && (
        <span class="row-icon">
          <Icon icon={ICON_DRAWINGS[row.icon]} />
        </span>
      )}
      {part.isLast && row.button && <RowButton button={row.button} />}
    </div>
  );
}

/** The button at the end of a row, a word in a box, which a click presses in place of the row; greyed where it cannot be
 * pressed. */
function RowButton({ button }: { button: UiRowButton }) {
  return (
    <span
      class={button.is_enabled ? 'row-button' : `row-button ${GREYED}`}
      data-target={button.target}
      title={button.hint}
    >
      {button.title}
    </span>
  );
}

/** The line over a group of a picker's rows, its heading, drawn as a table's heading row is. */
function GroupLine({ heading }: { heading: string }) {
  return (
    <div class="table-row heading">
      <span class="cursor-mark" />
      <span class={CELL_CLASS}>{heading}</span>
    </div>
  );
}

/** A part's columns as its rows' grid: the cursor's mark in the first, but where the rows have buttons; each column's
 * measure in cells, with the room of its line where it has one; and in the last the lights where a row has one, the
 * pictures where a row has one, in the room left over, and the buttons where a row has one, each at its right. A table
 * with pictures or buttons is as wide as its room, so its columns give way to them where the room is narrower than the
 * columns' measures, a text too long cut at its right, and no picture or button pushed out of the room. */
function partColumns(list: UiListDescription, part: UiTablePart): string[] {
  const isRoomBound = hasIcons(list) || hasButtons(list);
  const measures = list.headings.slice(part.start, part.end).map((heading) => {
    const room = [columnWidth(heading.cells), ...(heading.is_ruled ? [RULED_ROOM] : [])];
    const measure = `calc(${room.join(' + ')})`;
    return isRoomBound ? `minmax(0, ${measure})` : measure;
  });
  const mark = part.isFirst && !hasButtons(list) ? ['var(--cursor-mark-width)'] : [];
  const lights = part.isLast && list.rows.some((row) => row.light !== null) ? ['var(--light-size)'] : [];
  const icons = part.isLast && hasIcons(list) ? ['minmax(var(--icon-size), 1fr)'] : [];
  const buttons = part.isLast && hasButtons(list) ? ['var(--row-button-width)'] : [];
  return [...mark, ...measures, ...lights, ...icons, ...buttons];
}

/** How wide a table of several parts is with every part shown: so that a dialog it stands in keeps one width whichever
 * of its parts show. */
function width(list: UiListDescription, every: UiTablePart[]): string {
  const widths = every.map((part) => {
    const grid = partColumns(list, part);
    return `${grid.join(' + ')} + ${grid.length - 1} * ${COLUMN_GAP}`;
  });
  return `calc(${widths.join(' + ')} + ${every.length - 1} * ${PART_GAP})`;
}

function hasIcons(list: UiListDescription): boolean {
  return list.rows.some((row) => row.icon !== null);
}

function hasButtons(list: UiListDescription): boolean {
  return list.rows.some((row) => row.button !== undefined);
}

/** The list, its cursor, the drag under way and whether it is in a box, as a table is drawn from them. */
type UiTableProps = {
  list: UiListDescription;
  cursor: UiTargetId | null;
  drag?: UiDragDescription | null;
  isBoxed?: boolean;
};

/** A part's heading row and rows, the heading row where the columns have titles and stand in no box. */
function PartRows({ list, cursor, drag = null, isBoxed = false, part }: UiTableProps & { part: UiTablePart }) {
  const hasHeadings = list.headings.some((heading) => heading.title !== '');
  const headings = list.headings.slice(part.start, part.end);
  const rows = list.rows.map((row) => (
    <>
      {part.isFirst && row.heading !== null && <GroupLine heading={row.heading} />}
      <Row row={row} cursor={cursor} chosen={list.chosen} headings={list.headings} part={part} drag={drag} />
    </>
  ));
  return (
    <>
      {hasHeadings && !isBoxed && (
        <div class="table-row heading">
          {part.isFirst && <span class="cursor-mark" />}
          {headings.map((heading) => (
            <span class={cellClass(heading)}>{heading.title}</span>
          ))}
        </div>
      )}
      {rows}
    </>
  );
}

export function GlassTable({ list, cursor, drag = null, isBoxed = false }: UiTableProps) {
  const hasHeadings = list.headings.some((heading) => heading.title !== '');
  const every = parts(list.headings);
  const whole: UiTablePart = { start: 0, end: list.headings.length, isFirst: true, isLast: true };
  const isInParts = every.length > 1;
  const kinds = [hasIcons(list) && 'with-icons', hasButtons(list) && 'with-buttons', isInParts && 'in-parts'];
  const classes = ['table', ...kinds].filter(Boolean).join(' ');
  const style = isInParts
    ? { '--table-width': width(list, every) }
    : { '--table-columns': partColumns(list, whole).join(' ') };
  const body = isInParts ? (
    <ColumnRow style={UiGroupStyleValues.Columns} shown={list}>
      {every.map((part) => (
        <div class="table-part" style={{ '--table-columns': partColumns(list, part).join(' ') }}>
          <PartRows list={list} cursor={cursor} drag={drag} isBoxed={isBoxed} part={part} />
        </div>
      ))}
    </ColumnRow>
  ) : (
    <PartRows list={list} cursor={cursor} drag={drag} isBoxed={isBoxed} part={whole} />
  );
  const rows =
    list.shown_rows === null ? (
      body
    ) : (
      <ScrollBox rows={list.shown_rows} cursor={cursor}>
        {body}
      </ScrollBox>
    );
  return (
    <div class={classes} style={style}>
      {isBoxed ? (
        <div class="box">
          {hasHeadings && (
            <div class="column-heading">
              {list.headings.map((heading) => (
                <span>{heading.title}</span>
              ))}
            </div>
          )}
          <div class="boxed-rows">{rows}</div>
        </div>
      ) : (
        rows
      )}
    </div>
  );
}
