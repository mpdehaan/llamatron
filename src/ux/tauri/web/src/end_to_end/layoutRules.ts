// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
// The layout rules, each a few lines that read the real boxes of what the person sees and say what breaks it; the test
// door runs them on the glass and on the sidebar. Rule 4, that the regions and the glass are the same rectangles on
// every page, is held by comparing the boxes the door's `Stop` gives at each stop; rule 5, that nothing moves
// from tab to tab or as a value steps, by comparing the boxes `fieldBoxes` gives before and after.
import {
  CHARACTER_GRID,
  CLOCK,
  CURSOR,
  CUT_TEXT,
  DROPDOWN,
  FILTER,
  GAUGE,
  GLASS_PAGE,
  GLASS_STACK,
  LEAVING,
  PAGE_CAPTION,
  PATH,
  SIDEBAR_HEADING,
  SIDEBAR_LIST,
  SONG_BUTTON,
  STATUS,
  STATUS_SEPARATOR,
  STRIPE,
  SUBWINDOW,
  TOP_BAR,
} from '../classNames';
import { LineKindValues, RoleValues } from '../generated/descriptions';
import { ARTWORK_CLASS } from '../widgets/Artwork';
import { LEGEND_ROOM } from '../shell/Legend';
import { UNSEEN_TAB } from '../shell/Subwindow';
import { HOME } from '../shell/pageColor';
import { characters } from '../widgets/characters';
import { CELL_WIDTH_TOKEN, CENTERED_CELL_CLASS, SHAPES_CLASS, roleClass } from '../widgets/Drawing';
import { DRAG_BLOCK } from '../shell/DragBlock';
import { shownGlass } from '../shell/shownGlass';
import { TEXT_LINES } from '../widgets/FieldRow';
import { FOLD_MARK } from '../widgets/MarkedText';
import { PART_PANEL } from '../widgets/PartPanel';
import { TILE_CELL } from '../widgets/PartTiles';
import { HALF } from '../widgets/sheet';
import {
  ACROSS_MARK,
  COLUMN_HEADING,
  COLUMN_ROW,
  ENDS_ANYWHERE,
  FIELD,
  OVERFLOWS,
  RUN_AREA,
  SCROLL_AREA,
  SCROLL_FRAME,
  SCROLL_MARK,
  SET_CLOSER,
  FIELD_REMARK,
  TAB_ROW,
  boxOfShown,
  holdsMoreAcross,
  holdsMoreDown,
  lineOf,
} from '../widgets/scrolling';

/** Two edges this close are one edge: the engine places boxes on fractions of a pixel. */
const SAME_EDGE = 0.5;
/** A capital letter, as tall as any, and how far from its height a folding heading's mark may be, as a share of it. */
const CAPITAL = 'H';
const FOLD_MARK_SLACK = 0.15;
/** The size a character is drawn at to measure its ink, the side of the square it is drawn on, and the bytes of each of
 * the square's pixels, the last its opacity. */
const INK_SIZE = 40;
const INK_ROOM = 80;
const PIXEL_BYTES = 4;
const OPACITY_BYTE = 3;
/** How far a room may be from a number of spaces and be that many: the engine's fractions of a pixel. */
const SPACE_GRAIN = 0.1;
/** How far a row may stand past the area that scrolls it, which scrolls by whole pixels. */
const ROW_EDGE = 1;
/** How far a text may run past a box that clips it, in pixels: none a person could see, for WebKit cuts a text with an
 * ellipsis that runs past by the least part of a pixel. */
const CUT_EDGE = 0.01;
/** The characters a cell is measured over, so that one character's rounding does not count. */
const CELLS_MEASURED = 100;
/** The character a drawing's cell is measured by, and its tallest box and block characters, which reach the lines
 * above and below. */
const CELL = '0';
const REACHING = ['│', '█'];
/** The cut a name too long for its cell ends in. */
export const CUT = 'ellipsis';
/** What an element that draws all its content says of its overflow, and the most two boxes may share as one outline. */
const VISIBLE = 'visible';
const SHARED_BORDER = 1.5;
/** The most cursors a region shows; the fewest the glass shows, and the sidebar's list, which shows none until its
 * row's page is shown. */
const MOST_CURSORS = 1;
const LIST_FEWEST_CURSORS = 0;

/** The number of each layout rule, which its problems start with. */
const RULE = {
  RowsAlign: 1,
  ColumnsMeasure: 2,
  NothingOverlaps: 3,
  TablesTouch: 6,
  CutNamesWhole: 7,
  OneCursor: 8,
  DrawingsInOneGrid: 9,
  DrumsPartedOnce: 10,
  BottomsMeet: 11,
  TopsMeet: 12,
  FirstButtonOverGlass: 13,
  ClockOverGlass: 14,
  StripsLineUp: 15,
  DialogTabsWhole: 16,
  FieldsAboveDrawing: 17,
  CursorValueReads: 18,
  RollFillsItsBox: 19,
  ButtonsClearOfLegend: 20,
  StepsBoxCloses: 21,
  CharactersFitOneCell: 22,
  ScrollMarksClear: 23,
  TabRowsShowTheirEnds: 24,
  ChevronsClearOfText: 25,
  ChevronsLevelWithTheirRow: 26,
  TablePartsLevel: 27,
  MarksOnlyForWhatIsHeld: 28,
  ShapesInsideTheirDrawing: 29,
  TextOnItsShapes: 30,
  CirclesTakeTheirColors: 31,
  PickerMarksAlign: 32,
  TopBarButtonsLevel: 33,
  EveryScrollingBoxHasItsMark: 34,
  LegendKeysWhole: 35,
  ArtworkClearOfText: 36,
  CharactersDrawnAlone: 37,
  ScrollBoxesEndOnWholeLines: 38,
  FirstRowOnFirstLine: 39,
  CursorsRowWhole: 40,
  TableColumnsWholePixels: 41,
  LinesShowThrough: 42,
  SidebarEndsOnWholeRow: 43,
  TopBarIconsOneSize: 44,
  StatusEndsTheStrip: 45,
  CellsStandApart: 46,
  TextLargeEnough: 47,
  TabsDrawnAsTabs: 48,
  RemarksOverLegend: 49,
  ValuesWholeAcross: 50,
  WordsApart: 51,
  DrawingsAsTallAsTheirLines: 52,
  PicturesInTheirRoom: 53,
  LegendStaysInPlace: 54,
  AcrossMarkBetweenGridAndLegend: 55,
  ChevronArrowsInView: 56,
  BoxesHaveHeadings: 57,
  FoldMarksAsTallAsLetters: 58,
} as const;
type Rule = (typeof RULE)[keyof typeof RULE];
/** The rules that have looked at nothing since the rules were last run. */
const idle = new Set<Rule>();

/** The things a rule looks at, the rule idle no longer where there are any. */
function lookedAt<Thing>(rule: Rule, things: Thing[]): Thing[] {
  if (things.length > 0) {
    idle.delete(rule);
  }
  return things;
}

/** A text's whole width in an element's font, laid out on one line, whatever box holds it: a measure WebKit's
 * scrollWidth does not give of a text it cuts with an ellipsis. */
function widthInFontOf(element: HTMLElement, text: string): number {
  const style = getComputedStyle(element);
  const measure = document.createElement('span');
  measure.textContent = text;
  Object.assign(measure.style, {
    position: 'absolute',
    visibility: 'hidden',
    whiteSpace: 'pre',
    // Each part of the font by itself: the engine gives the whole font as no text while its ligatures are off.
    fontFamily: style.fontFamily,
    fontSize: style.fontSize,
    fontStyle: style.fontStyle,
    fontWeight: style.fontWeight,
    letterSpacing: style.letterSpacing,
    textTransform: style.textTransform,
    fontFeatureSettings: style.fontFeatureSettings,
  });
  document.body.append(measure);
  const width = measure.getBoundingClientRect().width;
  measure.remove();
  return width;
}

/** The width of one character cell of the glass's pixel type, as large as it is in an element. */
function cellWidth(element: HTMLElement): number {
  return widthInFontOf(element, CELL.repeat(CELLS_MEASURED)) / CELLS_MEASURED;
}

function isOneEdge(edges: number[]): boolean {
  const [first = 0] = edges;
  return edges.every((edge) => Math.abs(edge - first) < SAME_EDGE);
}

/** Each thing of a list with the one after it. */
export function pairs<Thing>(things: Thing[]): [Thing, Thing][] {
  return things.flatMap((thing, at) => {
    const after = things[at + 1];
    return after === undefined ? [] : [[thing, after]];
  });
}

/** Every element of a region a selector names that is drawn: one inside a column hidden whole is not. */
function all(region: HTMLElement, selector: string): HTMLElement[] {
  return [...region.querySelectorAll<HTMLElement>(selector)].filter((element) => !element.closest('[hidden]'));
}

/** The columns of a settings page's groups: a header's, over a pattern's drawing, set its words as the text UI did. */
const SETTINGS_ROWS = '.column-row:not(.header)';
const SETTINGS_COLUMNS = `${SETTINGS_ROWS} .column`;
/** The columns of the panel under a page's tiles, whose values end at the column's right edge, and every other. */
const PANEL_COLUMNS = `.${PART_PANEL} ${SETTINGS_COLUMNS}`;
const BOX_COLUMNS = `:not(.${PART_PANEL} *)`;
const HEADER_COLUMNS = '.column-row.header .column';
/** The gap between a header and the drawing under it, in pixels: none, as the text UI drew them. */
const HEADER_GAP = 0;

/** A field where the cursor stands on it: its whole line, or its cell of a line of two. */
export const FIELD_PLACE = '.field[data-target], .pair > .field-cell';
/** The second field of a line of two. */
const SECOND_CELL = '.pair > .field-cell:nth-child(2)';

/** The parts of a column's rows that share an edge: what they are, and which edge. */
type AlignedParts = { selector: string; name: string; edge: 'left' | 'right' };
const LABELS: AlignedParts = { selector: `.${FIELD} > .label`, name: 'labels', edge: 'left' };
const VALUES: AlignedParts = { selector: `.${FIELD} > .value`, name: 'values', edge: 'left' };
const GAUGE_NUMBERS = `.value > .${GAUGE} + *`;
const ALIGNED_PARTS: [columns: string, parts: AlignedParts[]][] = [
  [
    `${SETTINGS_COLUMNS}:not(.with-pairs)${BOX_COLUMNS}`,
    [LABELS, VALUES, { selector: GAUGE_NUMBERS, name: "gauges' numbers", edge: 'left' }],
  ],
  [
    `${PANEL_COLUMNS}:not(.with-pairs)`,
    [LABELS, VALUES, { selector: GAUGE_NUMBERS, name: "gauges' numbers", edge: 'right' }],
  ],
  [`${SETTINGS_COLUMNS}.with-pairs`, [LABELS, VALUES, { selector: SECOND_CELL, name: 'second values', edge: 'left' }]],
  [HEADER_COLUMNS, [LABELS]],
];

/** Rule 1: every label in a box of settings starts at one left edge, as every label of a header's column does; every
 * value starts at one left edge, as every gauge's number does, or ends at one right edge in the panel; and in a box with lines of two fields every second value
 * too. */
function rowsAlign(glass: HTMLElement): string[] {
  return ALIGNED_PARTS.flatMap(([columns, parts]) =>
    all(glass, columns).flatMap((column, at) =>
      parts
        .filter(({ selector, edge }) => {
          const aligned = lookedAt(RULE.RowsAlign, all(column, selector));
          return !isOneEdge(aligned.map((element) => element.getBoundingClientRect()[edge]));
        })
        .map(({ name, edge }) => `1: the ${name} of column ${at + 1} have different ${edge} edges`),
    ),
  );
}

/** Rule 32: every picker mark of a settings page's column stands at one place, the column's right, whatever other mark
 * stands before it; in a column with lines of two fields, where every mark stands right after its value, no rule. */
function pickerMarksAlign(glass: HTMLElement): string[] {
  return all(glass, `${SETTINGS_COLUMNS}:not(.with-pairs)`).flatMap((column, at) => {
    const rights = lookedAt(RULE.PickerMarksAlign, all(column, '.field .picker-mark')).map(
      (mark) => mark.getBoundingClientRect().right,
    );
    return isOneEdge(rights) ? [] : [`32: the picker marks of column ${at + 1} stand at different places`];
  });
}

/** Rule 33: every button of the top bar shown, the sidebar's mode keys, the song's button and every other, stands on
 * one top and one bottom, so that all are one height on one line. */
function topBarButtonsLevel(bar: HTMLElement): string[] {
  const buttons = all(bar, `.mode, .bar-button, .${SONG_BUTTON}`).filter(
    (button) => button.getClientRects().length > 0,
  );
  const first = buttons.at(0)?.getBoundingClientRect();
  if (!first) {
    return [];
  }
  return lookedAt(RULE.TopBarButtonsLevel, buttons)
    .filter((button) => {
      const box = button.getBoundingClientRect();
      return !isOneEdge([first.top, box.top]) || !isOneEdge([first.bottom, box.bottom]);
    })
    .map((button) => `33: ${button.dataset.action ?? button.className} is not as tall as the top bar's other buttons`);
}

/** Rule 44: every icon of the top bar shown is as tall as the sidebar's modes' beside it, its top on a whole pixel, and
 * after the modes, which share the sidebar's width, its left too, so that each is drawn sharp. */
function topBarIconsOneSize(bar: HTMLElement): string[] {
  const icons = all(bar, '.mode .icon, .bar-button .icon').filter((icon) => icon.getClientRects().length > 0);
  const tall = bar.querySelector('.mode .icon')?.getBoundingClientRect().height ?? 0;
  const isWhole = (edge: number) => Math.abs(edge - Math.round(edge)) < LEAST_PART;
  return lookedAt(RULE.TopBarIconsOneSize, icons)
    .filter((icon) => {
      const { left, top, height } = icon.getBoundingClientRect();
      return height !== tall || !isWhole(top) || !(isWhole(left) || icon.closest('.mode'));
    })
    .map((icon) => {
      const { left, top, height } = icon.getBoundingClientRect();
      const action = icon.closest<HTMLElement>('[data-action]')?.dataset.action ?? '';
      return `44: ${action}'s icon, ${height} tall at ${left}, ${top}, is not a mode's ${tall} on whole pixels`;
    });
}

/** The room an element has across for its content, inside its padding. */
function roomAcross(element: HTMLElement): number {
  const style = getComputedStyle(element);
  return element.clientWidth - parseFloat(style.paddingLeft) - parseFloat(style.paddingRight);
}

/** Whether an element that clips or shows a value shows all of it across; an area that scrolls may show a part. */
function isShownWhole(element: HTMLElement): boolean {
  const { clientWidth, scrollWidth, classList } = element;
  return clientWidth === 0 || classList.contains(SCROLL_AREA) || scrollWidth <= clientWidth + SAME_EDGE;
}

/** Whether a row's label ends before its value starts. */
function isLabelClear(row: HTMLElement): boolean {
  const [label, value] = ['.label', '.value'].map((part) => row.querySelector<HTMLElement>(`:scope > ${part}`));
  return (
    !label || !value || label.getBoundingClientRect().left + label.scrollWidth < value.getBoundingClientRect().left
  );
}

/** Rule 2: each row of a box of settings has the room its column's measure in cells says for its label and its value,
 * the gap between them beside it, or less where its row is set closer, and its content shows whole in it. */
function columnsMeasure(glass: HTMLElement): string[] {
  return all(glass, SETTINGS_COLUMNS).flatMap((column, at) => {
    const cell = cellWidth(column);
    const style = getComputedStyle(column);
    const cells = (part: string) => Number(style.getPropertyValue(`--${part}-cells`));
    const measure = (cells('label') + cells('value')) * cell;
    const isSetCloser = column.closest(`[${SET_CLOSER}]`) !== null;
    return lookedAt(RULE.ColumnsMeasure, all(column, `.${FIELD}`)).flatMap((row) => {
      const room = roomAcross(row) - parseFloat(getComputedStyle(row).columnGap);
      const isNoWider = room - measure <= 1;
      const isNoNarrower = isSetCloser || measure - room <= 1;
      const isMeasured = isNoWider && isNoNarrower;
      const isWhole = isMeasured && isLabelClear(row) && all(row, '.value, .value:not(.pair) *').every(isShownWhole);
      return isWhole ? [] : [`2: "${row.textContent}" in column ${at + 1} has ${room} pixels, not ${measure}`];
    });
  });
}

/** Whether an element is inside an area of the region that contains more than it shows, where it may be out of
 * sight. */
function isScrolledAway(element: HTMLElement, region: HTMLElement): boolean {
  return all(region, `.${SCROLL_AREA}`).some(
    (area) => area !== element && area.contains(element) && (holdsMoreDown(area) || holdsMoreAcross(area)),
  );
}

/** Whether one box lies wholly inside another. */
export function isInside(inner: DOMRect, outer: DOMRect): boolean {
  const edge = SAME_EDGE;
  return (
    inner.left >= outer.left - edge &&
    inner.top >= outer.top - edge &&
    inner.right <= outer.right + edge &&
    inner.bottom <= outer.bottom + edge
  );
}

/** Two boxes overlap where they share more than a hairline border, as tabs drawn side by side share theirs. */
function overlaps(one: DOMRect, other: DOMRect): boolean {
  const across = Math.min(one.right, other.right) - Math.max(one.left, other.left);
  const down = Math.min(one.bottom, other.bottom) - Math.max(one.top, other.top);
  return across > SHARED_BORDER && down > SHARED_BORDER;
}

/** Whether an element clips what it holds, so that what runs past its box is cut or scrolled, never drawn. */
function isClipping(element: HTMLElement): boolean {
  return getComputedStyle(element).overflowX !== VISIBLE;
}

/** Whether what runs past a clipping element's content at its right is only boxes holding a text cut with "…", whose
 * own room around the text the element cuts too, as the status on a strip narrower than the status's room. */
function runsPastOnlyByCutTexts(element: HTMLElement): boolean {
  const style = getComputedStyle(element);
  const contentRight =
    element.getBoundingClientRect().right - parseFloat(style.paddingRight) - parseFloat(style.borderRightWidth);
  const past = [...element.children].filter((child) => child.getBoundingClientRect().right > contentRight + SAME_EDGE);
  const holdsCutText = (child: Element) =>
    [child, ...child.querySelectorAll('*')].some((inner) => getComputedStyle(inner).textOverflow === CUT);
  return past.length > 0 && past.every(holdsCutText);
}

/** Whether a clipping element's contents run past its box: down, or across where it is no name cut with "…" nor
 * cuts only boxes holding one. */
function runsPast(element: HTMLElement): boolean {
  if (element.clientWidth === 0 || !isClipping(element)) {
    return false;
  }
  const isCut = getComputedStyle(element).textOverflow === CUT || runsPastOnlyByCutTexts(element);
  const isRunningAcross = element.scrollWidth > element.clientWidth + SAME_EDGE && !isCut;
  return isRunningAcross || element.scrollHeight > element.clientHeight + SAME_EDGE;
}

/** Rule 3, for an area that scrolls up and down alone, with no mark under it: nothing in it runs past its sides. */
function areasCutAcross(region: HTMLElement): string[] {
  return all(region, `.${SCROLL_AREA}`)
    .filter((area) => holdsMoreAcross(area) && !area.parentElement?.querySelector(`:scope > .${ACROSS_MARK}`))
    .map((area) => `3: ${area.className} contains more across than it shows, with no scroll mark under it`);
}

/** Rule 3: nothing overlaps; nothing runs past the region; only an area that says it scrolls scrolls. */
function nothingOverlapsOrRunsPast(region: HTMLElement): string[] {
  const scrolling = [region, ...all(region, '*')]
    .filter((element) => !element.classList.contains(SCROLL_AREA) && runsPast(element))
    .map((element) => `3: ${element.className || element.tagName} holds more than it shows, though it does not scroll`);
  return [
    ...nothingPlacedOverlapsOrRunsPast(region),
    ...scrolling,
    ...areasCutAcross(region),
    ...drawingsFitAcross(region),
  ];
}

/** Rule 3, for what a person points at: no target, button or area that scrolls overlaps another or runs past the
 * region. */
function nothingPlacedOverlapsOrRunsPast(region: HTMLElement): string[] {
  const box = region.getBoundingClientRect();
  const placed = all(region, `[data-target], [data-action], .${SCROLL_AREA}`).filter(
    (element) => !isScrolledAway(element, region),
  );
  const outside = lookedAt(RULE.NothingOverlaps, placed)
    .filter((element) => !isInside(element.getBoundingClientRect(), box))
    .map((element) => `3: "${element.textContent}" runs past its region`);
  const overlapping = placed.flatMap((element, at) =>
    placed
      .slice(at + 1)
      .filter((other) => !element.contains(other) && !other.contains(element))
      .filter((other) => overlaps(element.getBoundingClientRect(), other.getBoundingClientRect()))
      .map((other) => `3: "${element.textContent}" overlaps "${other.textContent}"`),
  );
  return [...outside, ...overlapping];
}

/** Rule 3, for a drawing: drawn for the room the glass gives it, its every line of text stands inside its box across,
 * none running past the right edge to be reached only by scrolling sideways. */
function drawingsFitAcross(region: HTMLElement): string[] {
  return all(region, `.${CHARACTER_GRID}`)
    .filter((drawing) => drawing.scrollWidth > drawing.clientWidth + SAME_EDGE)
    .map((drawing) => {
      const lines = drawing.textContent.split('\n');
      const longest = lines.reduce((widest, line) => (line.length > widest.length ? line : widest), '');
      return `3: a drawing's line runs past its region: "${longest.trim()}"`;
    });
}

/** Rule 6: a table's gaps between columns are all the one gap; its rows touch with no empty row between, a row's own
 * margin, such as the room above the sidebar's "+ Add" over its rule, counted as part of the row. */
function tablesTouch(region: HTMLElement): string[] {
  return all(region, '.table').flatMap((table, at) => {
    const rows = all(table, '.table-row:not(.heading)').map((row) => {
      const box = row.getBoundingClientRect();
      return { top: box.top - parseFloat(getComputedStyle(row).marginTop), bottom: box.bottom };
    });
    const gaps = all(table, '.table-row').flatMap((row) => {
      const cells = lookedAt(RULE.TablesTouch, all(row, '.cell')).map((cell) => cell.getBoundingClientRect());
      return pairs(cells).map(([before, after]) => after.left - before.right);
    });
    const isParted = pairs(rows).some(([before, after]) => Math.abs(after.top - before.bottom) > SAME_EDGE);
    return [
      ...(isOneEdge(gaps) ? [] : [`6: the gaps between table ${at + 1}'s columns differ`]),
      ...(isParted ? [`6: table ${at + 1}'s rows do not touch`] : []),
    ];
  });
}

/** The cells of the tables whose columns are their measures alone: neither those of a table as wide as its room, with
 * pictures at its right, nor those with the room of a line at their left. */
const MEASURED_CELLS = '.table:not(.with-icons) .cell:not(.ruled), .field-table .cell';
/** The least part of a pixel the engine places a box on. */
const LEAST_PART = 0.02;

/** Rule 41: each column of a table, of a list and of fields such as the Mod Matrix's alike, is a whole number of pixels
 * wide at every type size. */
function tableColumnsWholePixels(glass: HTMLElement): string[] {
  const cells = lookedAt(RULE.TableColumnsWholePixels, all(glass, MEASURED_CELLS));
  return cells.flatMap((cell) => {
    const { width } = cell.getBoundingClientRect();
    return Math.abs(width - Math.round(width)) < LEAST_PART
      ? []
      : [`41: the column of "${cell.textContent}" is ${width} pixels wide`];
  });
}

/** Rule 39: a tab's first row sits on its tab box's first line, as every tab's does, with nothing empty above it: the highest
 * words in the box stand within half a line of the box's top inside its padding, while the box is scrolled to its top.
 * A drawing alone in its box is measured by its own lines. */
function firstRowOnFirstLine(glass: HTMLElement): string[] {
  const box = glass.querySelector<HTMLElement>('.tab-box');
  if (!box || box.scrollTop > 0) {
    return [];
  }
  const worded = all(box, '*').filter((element) =>
    [...element.childNodes].some((node) => node.nodeType === Node.TEXT_NODE && (node.textContent ?? '').trim() !== ''),
  );
  if (worded.length === 0) {
    return [];
  }
  const style = getComputedStyle(box);
  const firstLine = box.getBoundingClientRect().top + parseFloat(style.paddingTop);
  const highest = Math.min(
    ...lookedAt(RULE.FirstRowOnFirstLine, worded).map((element) => element.getBoundingClientRect().top),
  );
  const halfLine = parseFloat(style.lineHeight) * HALF || parseFloat(style.fontSize) * HALF;
  return highest - firstLine > halfLine
    ? [`39: the tab's first row stands ${Math.round(highest - firstLine)}px below its box's first line`]
    : [];
}

/** Rule 7: a name too long for its cell ends in "…" and carries the whole name for the mouse-over. */
function cutNamesCarryTheirWhole(region: HTMLElement): string[] {
  const cut = all(region, '*')
    .filter((element) => element.clientWidth > 0 && element.scrollWidth > element.clientWidth + SAME_EDGE)
    .filter((element) => isClipping(element) && !element.classList.contains(SCROLL_AREA))
    .filter((element) => !runsPastOnlyByCutTexts(element));
  return lookedAt(RULE.CutNamesWhole, cut)
    .filter((element) => getComputedStyle(element).textOverflow !== CUT || element.title !== element.textContent)
    .map((element) => `7: "${element.textContent}" is cut without "…" and its whole name`);
}

/** Rule 8: one cursor shows in the region that has the keys and none in any other, at most one in the sidebar's list,
 * which shows none until its row's page is the one shown; a region with nothing a cursor stands on, such as a drawing
 * as the terminal draws it, has none. */
function oneCursor(region: HTMLElement, fewest: number): string[] {
  if (region.querySelector('[data-target]') === null) {
    return [];
  }
  const count = lookedAt(RULE.OneCursor, [...region.querySelectorAll(`.${CURSOR}`)]).length;
  return count >= fewest && count <= MOST_CURSORS ? [] : [`8: ${count} cursors show`];
}

/** Rule 9: a drawing as the terminal draws it sits in one grid: each line's characters stand a cell apart, a digit's
 * width each, and the tallest box and block characters it draws reach the lines above and below, so that its lines
 * meet; a drawing that draws none, such as the piano roll's taller rows, joins no characters across its lines. */
function drawingsSitInOneGrid(glass: HTMLElement): string[] {
  return all(glass, `.${CHARACTER_GRID}`).flatMap((drawing) => {
    const style = getComputedStyle(drawing);
    const type = document.createElement('canvas').getContext('2d');
    const text = drawing.firstChild;
    if (!type || !(text instanceof Text)) {
      return [];
    }
    type.font = `${style.fontWeight} ${style.fontSize} ${style.fontFamily}`;
    const cell = type.measureText(CELL).width;
    const line = Number.parseFloat(style.lineHeight);
    const short = REACHING.filter((character) => {
      const glyph = type.measureText(character);
      const isDrawn = drawing.textContent.includes(character);
      return isDrawn && glyph.actualBoundingBoxAscent + glyph.actualBoundingBoxDescent < line - SAME_EDGE;
    }).map((character) => `9: ${character} is shorter than the drawing's line, so its lines do not meet`);
    const range = document.createRange();
    let start = 0;
    const uneven = lookedAt(RULE.DrawingsInOneGrid, text.data.split('\n')).flatMap((row) => {
      range.setStart(text, start);
      range.setEnd(text, start + row.length);
      start += row.length + 1;
      const width = range.getBoundingClientRect().width;
      return Math.abs(width - characters(row).length * cell) < SAME_EDGE
        ? []
        : [`9: "${row.trim()}" is not a cell a character`];
    });
    return [...short, ...uneven];
  });
}

/** How many times its own size an element's style draws it. */
function drawnScale(element: Element): number {
  return new DOMMatrix(getComputedStyle(element).transform).a;
}

/** How long the longer side of a character is as an element's type draws it, in pixels, every type measured at one
 * size: the rows and the columns of pixels with ink, counted, since the engine rounds what a text's measure says. */
function inkLength(element: Element, character: string): number {
  const canvas = document.createElement('canvas');
  canvas.width = INK_ROOM;
  canvas.height = INK_ROOM;
  const drawing = canvas.getContext('2d');
  if (!drawing) {
    return 0;
  }
  const { fontWeight, fontFamily } = getComputedStyle(element);
  drawing.font = `${fontWeight} ${INK_SIZE}px ${fontFamily}`;
  drawing.textAlign = 'center';
  drawing.textBaseline = 'middle';
  drawing.fillText(character, INK_ROOM * HALF, INK_ROOM * HALF);
  const { data } = drawing.getImageData(0, 0, INK_ROOM, INK_ROOM);
  const columns = new Set<number>();
  const rows = new Set<number>();
  for (let pixel = 0; pixel < INK_ROOM * INK_ROOM; pixel += 1) {
    if ((data[pixel * PIXEL_BYTES + OPACITY_BYTE] ?? 0) > 0) {
      columns.add(pixel % INK_ROOM);
      rows.add(Math.floor(pixel / INK_ROOM));
    }
  }
  return Math.max(columns.size, rows.size);
}

/** Rule 58: the mark before a heading that folds is drawn about as tall as the heading's capitals, on its longer side. */
function foldMarksAsTallAsLetters(region: HTMLElement): string[] {
  return lookedAt(RULE.FoldMarksAsTallAsLetters, all(region, `.${FOLD_MARK}`)).flatMap((mark) => {
    const typeSize = (element: Element) => parseFloat(getComputedStyle(element).fontSize);
    // A mark the type lacks is in a box of its own inside, at the share of its size that fits one cell.
    const larger = (drawnScale(mark) * typeSize(mark.firstElementChild ?? mark)) / typeSize(mark);
    const share = (inkLength(mark, mark.textContent) * larger) / inkLength(mark, CAPITAL);
    return Math.abs(share - 1) <= FOLD_MARK_SLACK
      ? []
      : [`58: the mark ${mark.textContent} is ${share.toFixed(SIZE_DIGITS)} times as tall as its heading's capitals`];
  });
}

/** Rule 10: Arrange's line parting the drums from the other tracks stands on one column, the drums' add column's
 * where they have no tracks yet. */
function drumsPartedOnce(glass: HTMLElement): string[] {
  if (glass.querySelector('.arrange-grid') === null) {
    return [];
  }
  const count = lookedAt(RULE.DrumsPartedOnce, all(glass, '.track-header.drums-start')).length;
  return count === 1 ? [] : [`10: ${count} columns carry the line before the drums`];
}

/** Rule 11: the sidebar's foot, its buttons or else its glass, ends on the line the page's glass ends on. */
function bottomsMeet(sidebar: HTMLElement): string[] {
  const foot = sidebar.lastElementChild?.getBoundingClientRect();
  const page = document.querySelector(`.${GLASS_STACK}`)?.getBoundingClientRect();
  if (!foot || !page) {
    return [];
  }
  return isOneEdge(lookedAt(RULE.BottomsMeet, [foot.bottom, page.bottom]))
    ? []
    : [`11: the sidebar ends at ${foot.bottom}, the page's glass at ${page.bottom}`];
}

/** Rule 12: the sidebar's glass, which holds its filter box and its list, starts on the line the page's glass starts
 * on. */
function topsMeet(sidebar: HTMLElement): string[] {
  const first = sidebar.querySelector('.sidebar-glass')?.getBoundingClientRect();
  const page = document.querySelector(`.${GLASS_STACK}`)?.getBoundingClientRect();
  if (!first || !page) {
    return [];
  }
  return isOneEdge(lookedAt(RULE.TopsMeet, [first.top, page.top]))
    ? []
    : [`12: the sidebar's glass starts at ${first.top}, the page's glass at ${page.top}`];
}

/** Rule 13: the top bar's first part after the sidebar's mode keys, Back to Arrange where the window has room for it,
 * stands in line with the page's glass, its left edge the glass's. */
function firstButtonOverGlass(): string[] {
  const parts = all(document.body, `.${TOP_BAR} > :not(.modes, .button-bar), .${TOP_BAR} > .button-bar > *`);
  const first = parts.find((part) => part.getClientRects().length > 0)?.getBoundingClientRect();
  const stack = document.querySelector(`.${GLASS_STACK}`)?.getBoundingClientRect();
  if (!first || !stack || isOneEdge(lookedAt(RULE.FirstButtonOverGlass, [first.left, stack.left]))) {
    return [];
  }
  return [`13: the top bar's first button starts at ${first.left}, the glass at ${stack.left}`];
}

/** Rule 14: the top bar's clock ends on the right where the page's glass does. */
function clockOverGlass(): string[] {
  const clock = document.querySelector(`.${CLOCK}`)?.getBoundingClientRect();
  const stack = document.querySelector(`.${GLASS_STACK}`)?.getBoundingClientRect();
  if (!clock || !stack || isOneEdge(lookedAt(RULE.ClockOverGlass, [clock.right, stack.right]))) {
    return [];
  }
  return [`14: the clock ends at ${clock.right}, the glass at ${stack.right}`];
}

/** Rule 15: the sidebar's heading and the page's caption, strips of glass, stand on one line, of one height, taller
 * than the sidebar's filter box, each as wide as the glass under it: the heading the sidebar's glass's, the caption the
 * page's. */
function stripsLineUp(sidebar: HTMLElement): string[] {
  const box = (element: Element | null | undefined) => element?.getBoundingClientRect();
  const heading = box(sidebar.querySelector(`.${SIDEBAR_HEADING}`));
  const caption = box(document.querySelector(`.${PAGE_CAPTION}`));
  const glass = box(sidebar.querySelector('.sidebar-glass'));
  const page = box(document.querySelector(`.${GLASS_STACK}`));
  const filter = box(sidebar.querySelector(`.${FILTER}`));
  if (!heading || !caption || !glass || !page || !filter) {
    return ['15: a strip, the glass under it or the filter box is not shown'];
  }
  const low = caption.height > filter.height ? [] : [`15: the strips are ${caption.height} tall, as the filter box is`];
  const edges: [string, number[]][] = [
    ['the strips start on different lines', [heading.top, caption.top]],
    ['the strips end on different lines', [heading.bottom, caption.bottom]],
    ["the heading is not the sidebar's glass's width", [heading.left, glass.left]],
    ["the heading is not the sidebar's glass's width", [heading.right, glass.right]],
    ["the caption is not the page's glass's width", [caption.left, page.left]],
    ["the caption is not the page's glass's width", [caption.right, page.right]],
  ];
  const uneven = lookedAt(RULE.StripsLineUp, edges)
    .filter(([, both]) => !isOneEdge(both))
    .map(([problem, both]) => `15: ${problem}: ${both.join(', ')}`);
  return [...low, ...uneven];
}

/** The spaces of its type between the path and the status: as few as leave the separator out, and as few as hold it. */
const SPACES_APART = 4;
const SPACES_OF_SEPARATOR = 3;

/** The texts of the path cut for want of room, and whether its last part, whose page is shown, is among them. */
export function cutInPath(path: HTMLElement): { texts: string[]; isLastCut: boolean } {
  const cut = all(path, `.${CUT_TEXT}`).filter((element) => element.scrollWidth > element.clientWidth + SAME_EDGE);
  return {
    texts: cut.map((element) => element.textContent),
    isLastCut: cut.some((element) => element.closest('.path-part:last-child') !== null),
  };
}

/** The least width the styles give a text of the strip, which its room grows from. */
function leastWidth(element: HTMLElement): number {
  return parseFloat(getComputedStyle(element).flexBasis);
}

/** Rule 45: the path carries its whole text for the mouse-over, and is cut only where the strip is full, its last part
 * only once every part before it is as narrow as they get; the status, where one is told, ends where the strip's room
 * does, four spaces or more after the path, or else three with the separator between them; the status is cut only where
 * it stands that close, and the path beside it only once the status is as narrow as it gets; and the top bar's stripe
 * holds no words. */
function statusEndsTheStrip(): string[] {
  const strip = document.querySelector<HTMLElement>(`.${PAGE_CAPTION}`);
  const [path, status] = [PATH, STATUS].map((part) => strip?.querySelector<HTMLElement>(`:scope > .${part}`));
  const words = document.querySelector(`.${STRIPE}`)?.textContent ? ["45: the top bar's stripe holds words"] : [];
  if (!strip || !path) {
    return words;
  }
  const end = strip.getBoundingClientRect().right - parseFloat(getComputedStyle(strip).paddingRight);
  const problems = [...pathProblems(path, end), ...(status ? statusProblems({ strip, path, status, end }) : [])];
  return [...words, ...problems.filter(([isBroken]) => isBroken).map(([, problem]) => `45: ${problem}`)];
}

/** Whether each thing the path could break is broken, and what it says; the strip's room ending where given. */
function pathProblems(path: HTMLElement, end: number): [boolean, string][] {
  const cut = cutInPath(path);
  const isAlone = path.nextElementSibling === null;
  const earlier = all(path, '.path-part:not(:last-child)');
  const isRoomEarlier = earlier.some((part) => part.getBoundingClientRect().width > leastWidth(part) + SAME_EDGE);
  const right = path.getBoundingClientRect().right;
  return [
    [!path.title, 'the path has no whole text for the mouse-over'],
    [right > end + SAME_EDGE, `the path ends at ${right}, past the strip's room at ${end}`],
    [path.scrollWidth > path.clientWidth + SAME_EDGE, "the path's texts run past the room it has"],
    [isAlone && cut.texts.length > 0 && right < end - SHARED_BORDER, `${cut.texts.join(', ')} is cut with room left`],
    [cut.isLastCut && isRoomEarlier, "the path's last part is cut before the parts before it"],
  ];
}

type StripParts = { strip: HTMLElement; path: HTMLElement; status: HTMLElement; end: number };

/** Whether each thing the status beside the path could break is broken, and what it says. */
function statusProblems({ strip, path, status, end }: StripParts): [boolean, string][] {
  lookedAt(RULE.StatusEndsTheStrip, [status]);
  const told = status.getBoundingClientRect();
  const spaces = (told.left - path.getBoundingClientRect().right) / parseFloat(getComputedStyle(path).columnGap);
  const isSeparated = all(strip, `.${STATUS_SEPARATOR}`).some((separator) => separator.getClientRects().length > 0);
  const isClose = spaces < SPACES_APART - SPACE_GRAIN;
  const isAtEdge = Math.abs(spaces - SPACES_APART) <= SPACE_GRAIN;
  const isCut = all(status, `.${CUT_TEXT}`).some((text) => text.scrollWidth > text.clientWidth + SAME_EDGE);
  const isPathCut = cutInPath(path).texts.length > 0;
  return [
    [!isOneEdge([told.right, end]), `the status ends at ${told.right}, the strip's room at ${end}`],
    [spaces < SPACES_OF_SEPARATOR - SPACE_GRAIN, `the status starts ${spaces} spaces after the path`],
    [
      !isAtEdge && isSeparated !== isClose,
      `the separator ${isSeparated ? 'shows' : 'is left out'}, ${spaces} spaces being left`,
    ],
    [isCut && spaces > SPACES_OF_SEPARATOR + SPACE_GRAIN, `the status is cut with ${spaces} spaces left`],
    [isPathCut && told.width > leastWidth(status) + SAME_EDGE, 'the path is cut before the status is'],
    [isCut && told.width < leastWidth(status) - SAME_EDGE, `the status is cut to ${told.width}, less than its least`],
  ];
}

/** Rule 31: the circle starting the path is the color the top bar's stripe shows, but on Arrange the glass's ink, where
 * the stripe is Arrange's gray; and the circle before the sidebar's heading is the color of the chosen mode's icon
 * (3394). */
function circlesTakeTheirColors(sidebar: HTMLElement): string[] {
  const color = (selector: string, property: 'color' | 'backgroundColor', within: ParentNode = document) => {
    const element = within.querySelector(selector);
    return element ? getComputedStyle(element)[property] : null;
  };
  const isOnArrange = document.querySelector(`.${PAGE_CAPTION} [data-page-color='${HOME}']`) !== null;
  const stripe = color(`.${STRIPE}`, 'backgroundColor');
  const ink = color(`.${PAGE_CAPTION}`, 'color');
  const circles: [string, string | null, string | null][] = [
    [
      isOnArrange ? "Arrange's circle and the glass's ink" : "the path's circle and the stripe",
      color(`.${PAGE_CAPTION} .color-dot`, 'backgroundColor'),
      isOnArrange ? ink : stripe,
    ],
    [
      "the heading's circle and the chosen mode's icon",
      color(`.${SIDEBAR_HEADING} .color-dot`, 'backgroundColor', sidebar),
      color('.modes .mode.chosen .icon', 'color'),
    ],
  ];
  return lookedAt(RULE.CirclesTakeTheirColors, circles)
    .filter(([, circle, own]) => circle === null || circle !== own)
    .map(([what, circle, own]) => `31: ${what} differ: ${circle}, ${own}`);
}

/** Rule 16: every text of each of a dialog's tabs, the one shown and those drawn unseen under it, and of an open
 * dropdown's rows, shows whole, as a person sees it: its whole width, measured in its own font, runs past neither its
 * own box nor any box round it, up to the dialog or dropdown itself, that clips what runs past it; a box that scrolls
 * cuts nothing; a text hidden whole, as a column a row of columns hides, is not drawn and cuts nothing. */
export function dialogTabsWhole(): string[] {
  return [...document.querySelectorAll<HTMLElement>(`.${SUBWINDOW} .tab-look, .${DROPDOWN}`)].flatMap((look) => {
    const dialog = look.closest<HTMLElement>(`.${SUBWINDOW}, .${DROPDOWN}`);
    const texts = [...look.querySelectorAll<HTMLElement>('*')].filter(
      (element) =>
        element.childElementCount === 0 && element.textContent.trim() !== '' && element.getClientRects().length > 0,
    );
    const isCut = (element: HTMLElement) => {
      const box = element.getBoundingClientRect();
      const style = getComputedStyle(element);
      const right = box.left + Number.parseFloat(style.paddingLeft) + widthInFontOf(element, element.textContent);
      const ownRight = box.right - Number.parseFloat(style.paddingRight);
      if (style.overflowX !== 'visible' && right > ownRight + CUT_EDGE) {
        return true;
      }
      for (let at = element.parentElement; at && at !== dialog?.parentElement; at = at.parentElement) {
        const overflow = getComputedStyle(at).overflowX;
        const isClipping = overflow === 'hidden' || overflow === 'clip';
        if (isClipping && right > at.getBoundingClientRect().left + at.clientLeft + at.clientWidth + CUT_EDGE) {
          return true;
        }
      }
      return false;
    };
    return lookedAt(RULE.DialogTabsWhole, texts)
      .filter(isCut)
      .map((element) => `16: a dialog's tab or a dropdown cuts "${element.textContent}"`);
  });
}

/** Rule 38: an area of text that scrolls inside its own box beside its scroll mark and holds more than it
 * shows ends on a whole line of its text, so that no row shows cut in half (the user, 2026-12-14). */
function scrollBoxesEndOnWholeLines(glass: HTMLElement): string[] {
  const areas = all(glass, `.${SCROLL_FRAME}:not([${ENDS_ANYWHERE}]) > .${SCROLL_AREA}`);
  const holdingMore = areas.filter((area) => lineOf(area) > 0 && holdsMoreDown(area));
  return lookedAt(RULE.ScrollBoxesEndOnWholeLines, holdingMore).flatMap((area) => {
    const line = lineOf(area);
    const style = getComputedStyle(area);
    const shown = area.clientHeight - parseFloat(style.paddingTop) - parseFloat(style.paddingBottom);
    const cut = shown % line;
    return cut > SAME_EDGE && line - cut > SAME_EDGE
      ? [`38: a scroll box cuts a line, ${Math.round(cut)}px of it shown`]
      : [];
  });
}

/** Rule 40: the row the keys' cursor is on shows whole in the area that scrolls it, where the area holds more than it
 * shows, so that a page, a list or a dropdown that opens on a row past its foot shows that row uncut. */
function cursorsRowWhole(): string[] {
  const cursors = all(document.body, `.${SCROLL_AREA} .${CURSOR}`).flatMap((row) => {
    const area = row.closest<HTMLElement>(`.${SCROLL_AREA}`);
    const isShown = row.getClientRects().length > 0 && !row.closest(`.${LEAVING}, .${UNSEEN_TAB}`);
    return area && isShown && holdsMoreDown(area) ? [{ row, area }] : [];
  });
  return lookedAt(RULE.CursorsRowWhole, cursors).flatMap(({ row, area }) => {
    const [place, room] = [row.getBoundingClientRect(), area.getBoundingClientRect()];
    const isWhole = place.top >= room.top - ROW_EDGE && place.bottom <= room.bottom + ROW_EDGE;
    return isWhole ? [] : [`40: the cursor's row "${row.textContent}" is cut by the area that scrolls it`];
  });
}

/** Rule 50: a value of a settings page's column ends, with its marks, inside the area that scrolls it, so that no value
 * is cut at the area's right edge. */
function valuesWholeAcross(glass: HTMLElement): string[] {
  const lines = all(glass, `${SETTINGS_COLUMNS} > :is(.${FIELD}, .${FIELD_REMARK})`);
  const shown = lines.filter((line) => line.getClientRects().length > 0);
  return lookedAt(RULE.ValuesWholeAcross, shown).flatMap((field) => {
    const area = field.closest<HTMLElement>(`.${SCROLL_AREA}`);
    const past = area ? boxOfShown([field]).right - area.getBoundingClientRect().right : 0;
    return past > SAME_EDGE ? [`50: "${field.textContent}" ends ${Math.round(past)}px past the area it is in`] : [];
  });
}

/** Rule 43: the sidebar's list ends on a whole row, its groups' headings counted, so that its foot cuts none. */
function sidebarEndsOnWholeRow(sidebar: HTMLElement): string[] {
  const areas = all(sidebar, `.${SIDEBAR_LIST} > .${SCROLL_AREA}`);
  return lookedAt(RULE.SidebarEndsOnWholeRow, areas).flatMap((area) => {
    const foot = area.getBoundingClientRect().bottom;
    const isCut = ({ top, bottom }: DOMRect) => top < foot - ROW_EDGE && bottom > foot + ROW_EDGE;
    return all(area, '.table-row')
      .filter((row) => isCut(row.getBoundingClientRect()))
      .map((row) => `43: the sidebar's foot cuts its row "${row.textContent}"`);
  });
}

/** Rule 17: a page's fields stand at the top of its tab box, its drawing below them, at least a line between, as on
 * every edit panel: a scale's, a draw's; a header's fields, as over a pattern's drawing, directly above it. */
function fieldsAboveDrawing(glass: HTMLElement): string[] {
  const drawing = glass.querySelector(`.tab-box > .${CHARACTER_GRID}`);
  const fields = [...glass.querySelectorAll('.tab-box .field')].map((field) => field.getBoundingClientRect());
  const [first] = fields;
  if (!drawing || !first) {
    return [];
  }
  const isHeader = glass.querySelector('.tab-box .column-row.header') !== null;
  const line = isHeader ? HEADER_GAP : first.height;
  const lowest = Math.max(...lookedAt(RULE.FieldsAboveDrawing, fields).map((field) => field.bottom));
  const isAbove = lowest + line <= drawing.getBoundingClientRect().top + SAME_EDGE;
  return isAbove ? [] : ['17: the fields do not stand above the drawing, a line or more between'];
}

/** A tab of the page on the glass, in its row of tabs or on its tile. */
export const TAB = `.tabs .tab, .${TILE_CELL}`;

/** The title of a tab: the one it says it has where its tile shows a shorter one, else the one it shows. */
export const titleOf = (tab: Element) =>
  tab.getAttribute('aria-label') ?? tab.querySelector('.tab-title')?.textContent ?? '';

/** The title of the tab chosen on a glass; none on a page of no tabs. */
export function chosenTab(glass: Element | null | undefined): string | null {
  const chosen = [...(glass?.querySelectorAll(TAB) ?? [])].find((tab) => tab.classList.contains('chosen'));
  return chosen ? titleOf(chosen) : null;
}

/** The tab of a pattern's page that draws the piano roll, which has a pitch for every line the glass has. */
const ROLL_TAB = 'Roll';

/** Rule 19: a pattern's piano roll fills its tab box: its last line of text ends within one line of the box's bottom
 * inside its padding, a taller glass drawing more pitches (the user, 2026-12-14). */
function drawingFillsItsBox(glass: HTMLElement): string[] {
  const chosen = chosenTab(glass);
  const drawing = glass.querySelector<HTMLElement>(`.tab-box.drawing > .${CHARACTER_GRID}`);
  if (chosen !== ROLL_TAB) {
    return [];
  }
  const box = drawing?.parentElement;
  if (!drawing || !box || drawing.textContent.trim() === '') {
    return [];
  }
  lookedAt(RULE.RollFillsItsBox, [drawing]);
  const text = document.createRange();
  text.selectNodeContents(drawing);
  const style = getComputedStyle(box);
  const line = parseFloat(getComputedStyle(drawing).lineHeight);
  const room = box.getBoundingClientRect().bottom - parseFloat(style.paddingBottom);
  const gap = room - text.getBoundingClientRect().bottom;
  return gap > line + SAME_EDGE ? [`19: the drawing ends ${Math.round(gap / line)} lines above its box's bottom`] : [];
}

/** Rule 20: a page's own buttons, such as Listen and Stop, stand a blank line or more above the legend under them. */
function buttonsClearOfLegend(glass: HTMLElement): string[] {
  const buttons = glass.querySelector('.page-buttons');
  const legend = glass.querySelector('.page-legend');
  if (!buttons || !legend) {
    return [];
  }
  lookedAt(RULE.ButtonsClearOfLegend, [buttons, legend]);
  const line = parseFloat(getComputedStyle(glass).lineHeight);
  const gap = legend.getBoundingClientRect().top - buttons.getBoundingClientRect().bottom;
  return gap + SAME_EDGE >= line ? [] : ["20: the page's buttons stand less than a line above the legend"];
}

/** Rule 35: every key of the legend shows its keys and its whole title inside the glass, none cut, with "…" or
 * without, nor standing past the glass's foot (3622 A). */
function legendKeysWhole(glass: HTMLElement): string[] {
  const style = getComputedStyle(glass);
  const box = glass.getBoundingClientRect();
  const room = new DOMRect(
    box.left + parseFloat(style.paddingLeft),
    box.top + parseFloat(style.paddingTop),
    box.width - parseFloat(style.paddingLeft) - parseFloat(style.paddingRight),
    box.height - parseFloat(style.paddingTop) - parseFloat(style.paddingBottom),
  );
  return lookedAt(RULE.LegendKeysWhole, all(glass, '.page-legend-key'))
    .filter((key) => {
      const parts = [key, ...all(key, '*')];
      const isCut = parts.some(
        (part) => part.scrollWidth > part.clientWidth + SAME_EDGE || getComputedStyle(part).textOverflow === CUT,
      );
      return isCut || !isInside(key.getBoundingClientRect(), room);
    })
    .map((key) => `35: the legend's key "${key.textContent}" is not shown whole`);
}

/** The lines of the frame around a drawing's grid; none where it draws no grid. */
function frameLines(drawing: Element | null | undefined): Element[] {
  return [...(drawing?.querySelectorAll(`.${SHAPES_CLASS} > line.${roleClass(RoleValues.GridFrame)}`) ?? [])];
}

/** Where a drawing's grid is, by its frame, which a line of text over the grid can be wider than; the drawing's own box
 * where it draws no grid. */
export function gridPlace(drawing: Element): DOMRect {
  const sides = frameLines(drawing).map((line) => line.getBoundingClientRect());
  if (sides.length === 0) {
    return drawing.getBoundingClientRect();
  }
  const [left, top] = [Math.min(...sides.map((side) => side.left)), Math.min(...sides.map((side) => side.top))];
  const right = Math.max(...sides.map((side) => side.right));
  const bottom = Math.max(...sides.map((side) => side.bottom));
  return new DOMRect(left, top, right - left, bottom - top);
}

/** Whether a drawing ends on a rule of its frame: a line of the frame across it, as low as any line of the frame. */
function endsOnFrameRule(drawing: Element | null | undefined): boolean {
  const frame = frameLines(drawing);
  const dots = (line: Element) => [Number(line.getAttribute('y1')), Number(line.getAttribute('y2'))];
  const lowest = Math.max(...frame.map((line) => Math.max(...dots(line))));
  return frame.some((line) => dots(line).every((y) => y === lowest));
}

/** Rule 21: a pattern's steps, in sections, close their box under the last section, open or closed: the drawing after
 * the sections, or else the last section's own, ends on the frame's rule. */
function stepsBoxCloses(glass: HTMLElement): string[] {
  const sections = glass.querySelector('.tab-box > .sections');
  if (!sections) {
    return [];
  }
  lookedAt(RULE.StepsBoxCloses, [sections]);
  const after = sections.nextElementSibling;
  const last = after?.classList.contains(CHARACTER_GRID) ? after : sections.lastElementChild;
  return endsOnFrameRule(last) ? [] : ["21: the steps' box is not closed under its last section"];
}

/** A text of the printable characters of the first 128, which every type of the glass draws one cell wide. */
const PLAIN_CHARACTER = /^[ -~]$/u;
/** The label type as an element's style names it first, whose characters are each as wide as they are. */
const LABEL_TYPE = /^['"]?labels\b/u;

function isInLabelType(element: HTMLElement): boolean {
  return LABEL_TYPE.test(getComputedStyle(element).fontFamily);
}

/** The class of the box a character is fitted to one cell in (oneCellCharacters.tsx). */
const ONE_CELL = 'one-cell';
/** The digits after the point a size is given with in a rule's message. */
const SIZE_DIGITS = 2;

/** Rule 22's message for a character not one cell wide: the widths measured, the type measured in and whether that type
 * had loaded, since a type not yet loaded is measured in the one the system falls back to. */
function notOneCell(character: string, width: number, cell: number, font: string): string {
  const loaded = document.fonts.check(font) ? 'loaded' : 'not loaded';
  return `22: ${character} is not one cell wide: ${width.toFixed(SIZE_DIGITS)} pixels where a cell is ${cell.toFixed(SIZE_DIGITS)}, in ${font}, ${loaded}`;
}

/** Rule 22: every character on the glass beyond the printable first 128, such as a clip's ∞ on Arrange or the × of its
 * ×8, is one cell wide in the type around it, but in the label type, which has no cells, however soon after the
 * page opened it was measured: a character in its box by the width the box takes in its line, as before a folding
 * heading's mark is drawn larger, any other by its width in that type, since the engine gives a part of a text's line
 * the whole pixels around it. */
function charactersFitOneCell(glass: HTMLElement): string[] {
  const type = document.createElement('canvas').getContext('2d');
  const problems = new Set<string>();
  const texts = document.createTreeWalker(glass, NodeFilter.SHOW_TEXT);
  for (let text = texts.nextNode(); text; text = texts.nextNode()) {
    const holder = text.parentElement;
    const isBoxed = holder?.classList.contains(ONE_CELL) ?? false;
    const place = isBoxed ? holder?.parentElement : holder;
    if (!type || !holder || !place || holder.getClientRects().length === 0 || isInLabelType(place)) {
      continue;
    }
    const style = getComputedStyle(place);
    type.font = `${style.fontWeight} ${style.fontSize} ${style.fontFamily}`;
    const cell = type.measureText(CELL).width;
    const others = characters(text.textContent ?? '').filter((character) => !PLAIN_CHARACTER.test(character));
    for (const character of lookedAt(RULE.CharactersFitOneCell, others)) {
      const width = isBoxed
        ? holder.getBoundingClientRect().width / drawnScale(place)
        : type.measureText(character).width;
      if (Math.abs(width - cell) >= SAME_EDGE) {
        problems.add(notOneCell(character, width, cell, type.font));
      }
    }
  }
  return [...problems];
}

/** The marks a click scrolls by: the chevrons of a row of tabs or of a column group, and an area's text arrows. */
const SCROLL_MARKS = `[data-scroll-run], .${SCROLL_MARK}`;

/** Rule 23: every scroll mark shown on the glass, a scroll mark's track and a row's chevrons, overlaps no other shown
 * mark and no target shown, a drawing's target being its grid, so that nothing a person clicks is over another (3126). */
function scrollMarksClear(glass: HTMLElement): string[] {
  const isShown = (element: HTMLElement) => element.getClientRects().length > 0 && !isScrolledAway(element, glass);
  const marks = all(glass, SCROLL_MARKS).filter(isShown);
  const targets = all(glass, '[data-target]').filter(isShown);
  return lookedAt(RULE.ScrollMarksClear, marks).flatMap((mark, at) =>
    [...marks.slice(at + 1), ...targets]
      .filter((other) => !other.contains(mark) && !mark.contains(other))
      .filter((other) => overlaps(mark.getBoundingClientRect(), gridPlace(other)))
      .map((other) => `23: "${mark.textContent}" overlaps "${other.textContent}"`),
  );
}

/** Why a row of tabs' chevron is not seen: it is not what a person sees at its middle, or a target or text row beside
 * the row, as a dialog's list, overlaps it; none where it is seen. */
export function unseenBecause(mark: HTMLElement, row: HTMLElement): string | null {
  const box = mark.getBoundingClientRect();
  const top = document.elementFromPoint(box.left + box.width * HALF, box.top + box.height * HALF);
  if (box.width === 0 || top === null || !mark.contains(top)) {
    return 'something is drawn over it';
  }
  const around = row.closest<HTMLElement>(`.${SUBWINDOW}`) ?? row.parentElement;
  const others = around ? all(around, '[data-target], .table-row') : [];
  const covering = others
    .filter((other) => !row.contains(other) && other.getClientRects().length > 0)
    .find((other) => overlaps(box, other.getBoundingClientRect()));
  const under = covering?.getBoundingClientRect();
  return under
    ? `"${covering?.textContent}" overlaps it, from ${under.top} to ${under.bottom}, the mark ${box.top} to ${box.bottom}`
    : null;
}

/** Rule 24: every row of tabs shown, a page's or a dialog's, shows its chevron at each end that has tabs past it,
 * seen over whatever stands under the row, and draws each tab whole or not at all, none cut at either end; while a
 * dialog is open, its own row alone, the page's standing under it. */
function tabRowsShowTheirEnds(): string[] {
  const top = document.querySelector(`.${SUBWINDOW}`) ?? document;
  const rows = [...top.querySelectorAll<HTMLElement>(`.${TAB_ROW}`)].filter(
    (row) => row.getClientRects().length > 0 && !row.closest(`.${LEAVING}`),
  );
  return rows.flatMap((row) => {
    const strip = row.querySelector<HTMLElement>('nav')?.getBoundingClientRect();
    const marks = [
      ['before', row.hasAttribute('data-more-before')],
      ['after', row.hasAttribute('data-more-after')],
    ] as const;
    const unseen = marks.flatMap(([end, isMore]) => {
      const mark = row.querySelector<HTMLElement>(`.chevron.${end}`);
      const why = !isMore ? null : mark ? unseenBecause(mark, row) : 'it is not drawn';
      return why === null ? [] : [`24: the chevron ${end} the tabs is not seen: ${why}`];
    });
    if (!strip) {
      return unseen;
    }
    const cut = lookedAt(RULE.TabRowsShowTheirEnds, [...row.querySelectorAll<HTMLElement>('.tab')])
      .map((tab) => ({ tab, box: tab.getBoundingClientRect() }))
      .filter(({ box }) => {
        const isPartly = box.right > strip.left + SAME_EDGE && box.left < strip.right - SAME_EDGE;
        return isPartly && !isInside(box, strip);
      })
      .map(
        ({ tab, box }) =>
          `24: the tab ${tab.textContent} is cut at the row's end: it spans ${box.left} to ${box.right}, the row ${strip.left} to ${strip.right}`,
      );
    return [...unseen, ...cut];
  });
}

/** The rows of whole items on the page, of tabs and of columns, whose ends show chevrons. */
function rowsOfWholeItems(): HTMLElement[] {
  const rows = [...document.querySelectorAll<HTMLElement>(`.${TAB_ROW}, .${COLUMN_ROW}`)];
  return rows.filter((row) => !row.closest(`.${LEAVING}`));
}

/** The chevrons a row of whole items shows, and the items it shows. */
function shownChevrons(row: HTMLElement): HTMLElement[] {
  const chevrons = [...row.querySelectorAll<HTMLElement>(':scope > .chevron')];
  return chevrons.filter((chevron) => chevron.getClientRects().length > 0);
}
function shownItems(row: HTMLElement): HTMLElement[] {
  return [...row.querySelectorAll<HTMLElement>(`:scope > [${RUN_AREA}] > :not([hidden])`)];
}

/** Rule 25: every chevron shown at an end of a row of tabs or of columns, as a page's column group's or Help's keys
 * list's, is in the margin beside the row, clear of its text and its items and of the edge of the glass or the
 * dialog it is on. */
function chevronsInTheMargin(): string[] {
  return rowsOfWholeItems().flatMap((row) => {
    const under = textsUnderChevrons(row).map((text) => `25: a chevron is over its row's text ${text}`);
    const around = row.closest<HTMLElement>(`.${SUBWINDOW}, .glass`)?.getBoundingClientRect();
    const crowded = shownChevrons(row).filter((chevron) => {
      const box = chevron.getBoundingClientRect();
      const isOnItem = shownItems(row).some((item) => overlaps(item.getBoundingClientRect(), box));
      return isOnItem || (around && !(box.left > around.left && box.right < around.right));
    });
    return [...under, ...crowded.map(() => '25: a chevron touches its row or the edge of what it is on')];
  });
}

/** The texts of a row of whole items that a chevron shown at its ends is over, for rule 25. */
export function textsUnderChevrons(row: HTMLElement): string[] {
  const chevrons = shownChevrons(row);
  const texts = [...row.querySelectorAll<HTMLElement>('*')].filter(
    (element) =>
      element.childElementCount === 0 && element.textContent.trim() !== '' && element.getClientRects().length > 0,
  );
  const isUnder = (text: HTMLElement) =>
    lookedAt(RULE.ChevronsClearOfText, chevrons).some((chevron) =>
      overlaps(text.getBoundingClientRect(), chevron.getBoundingClientRect()),
    );
  return texts.filter(isUnder).map((text) => text.textContent);
}

/** Rule 26: every chevron shown at an end of a row of tabs or of columns is level with the items shown: from their
 * top to the bottom of the tallest. */
function chevronsLevelWithTheirRow(): string[] {
  return rowsOfWholeItems().flatMap((row) => {
    const shown = shownItems(row);
    if (shown.length === 0) {
      return [];
    }
    const top = Math.min(...shown.map((item) => item.getBoundingClientRect().top));
    const bottom = Math.max(...shown.map((item) => item.getBoundingClientRect().bottom));
    return lookedAt(RULE.ChevronsLevelWithTheirRow, shownChevrons(row))
      .map((chevron) => chevron.getBoundingClientRect())
      .filter((chevron) => !isOneEdge([chevron.top, top]) || !isOneEdge([chevron.bottom, bottom]))
      .map((chevron) => `26: a chevron spans ${chevron.top} to ${chevron.bottom}, its row's items ${top} to ${bottom}`);
  });
}

/** Rule 56: the arrow of a chevron whose row is scrolled partly out of view is whole in the part in view, wherever
 * that part is as tall as the arrow. */
function chevronArrowsInView(): string[] {
  return rowsOfWholeItems().flatMap((row) => {
    const room = row.closest<HTMLElement>(`.${SCROLL_AREA}`)?.getBoundingClientRect();
    if (!room) {
      return [];
    }
    return lookedAt(RULE.ChevronArrowsInView, shownChevrons(row)).flatMap((chevron) => {
      const bar = chevron.getBoundingClientRect();
      const arrow = (chevron.querySelector('.icon') ?? chevron).getBoundingClientRect();
      const [top, bottom] = [Math.max(bar.top, room.top), Math.min(bar.bottom, room.bottom)];
      const isOutside = arrow.top < top - SAME_EDGE || arrow.bottom > bottom + SAME_EDGE;
      return isOutside && bottom - top >= arrow.height
        ? [`56: a chevron's arrow spans ${arrow.top} to ${arrow.bottom}, its bar in view ${top} to ${bottom}`]
        : [];
    });
  });
}

/** The columns of a row of a page's boxes that are in a box: alone in one, or beside others in one. */
const BOXED_COLUMNS = ':is(.column.box, .column-box > .column)';

/** Rule 57: every column of a page's boxes has a heading, but the box at the top of the page, alone in the first row,
 * with what names the page's thing and the rows under it. */
function boxesHaveHeadings(glass: HTMLElement): string[] {
  const rows = all(glass, SETTINGS_ROWS).map((row) => all(row, BOXED_COLUMNS));
  const [first, ...others] = rows;
  const headed = [...(first && first.length > 1 ? first : []), ...others.flat()];
  return lookedAt(RULE.BoxesHaveHeadings, headed)
    .filter((column) => !column.querySelector(`.${COLUMN_HEADING}`))
    .map((column) => `57: the box of "${column.querySelector(`.${FIELD}`)?.textContent}" has no heading`);
}

/** Rule 27: a table drawn in parts, as Help's keys list, stands each shown part's rows on the same lines as the first
 * shown part's, its heading row included. */
function tablePartsRowsLevel(): string[] {
  const tables = all(document.body, '.table.in-parts').filter((table) => !table.closest(`.${LEAVING}`));
  return tables.flatMap((table) => {
    const tops = (part: HTMLElement) => all(part, '.table-row').map((row) => row.getBoundingClientRect().top);
    const [first = [], ...later] = all(table, '.table-part').map(tops);
    return lookedAt(RULE.TablePartsLevel, later).flatMap((rows) =>
      rows
        .filter((top, line) => !isOneEdge([top, first[line] ?? top]))
        .slice(0, 1)
        .map((top) => `27: a table's later part shown has a row at ${top}, off the first part's lines`),
    );
  });
}

/** What an area that scrolls contains that a person reads or clicks, as against its blank room: a column's heading and a
 * text area's lines among them. */
const HELD_THINGS = `[data-target], .table-row, .field, .info, .${COLUMN_HEADING}, .${CHARACTER_GRID}, .${TEXT_LINES}`;

/** Rule 28: every area's scroll mark, the tab box's, a boxed list's, the sidebar list's and every other, shows only
 * where something it holds stands past its room, never for blank lines alone. */
function marksShowOnlyForWhatIsHeld(): string[] {
  const frames = [...document.querySelectorAll<HTMLElement>(`.${SCROLL_FRAME}[${OVERFLOWS}]`)].filter(
    (frame) => frame.getClientRects().length > 0 && !frame.closest(`.${LEAVING}`),
  );
  return lookedAt(RULE.MarksOnlyForWhatIsHeld, frames).flatMap((frame) => {
    const area = frame.querySelector<HTMLElement>(`:scope > .${SCROLL_AREA}`);
    if (!area) {
      return [];
    }
    const room = area.getBoundingClientRect();
    const isPast = (thing: HTMLElement) => {
      const box = thing.getBoundingClientRect();
      return box.height > 0 && (box.bottom > room.bottom + SAME_EDGE || box.top < room.top - SAME_EDGE);
    };
    return all(area, HELD_THINGS).some(isPast)
      ? []
      : [`28: ${area.className} shows its scroll mark with only blank lines past its room`];
  });
}

/** The overflow of a box that scrolls what it holds. */
const SCROLLING = ['auto', 'scroll'];

/** Rule 34: everything that scrolls is an area that scrolls beside its scroll mark, the one way the window scrolls
 * (3387 A), so that no other way comes back: no box scrolls on its own,
 * with the engine's bars or with none. A box to type into scrolls its own text. */
function everyScrollingBoxHasItsMark(): string[] {
  const boxes = [...document.querySelectorAll<HTMLElement>('body *:not(input, textarea)')].filter((box) => {
    const style = getComputedStyle(box);
    const isDown = SCROLLING.includes(style.overflowY) && holdsMoreDown(box);
    const isAcross = SCROLLING.includes(style.overflowX) && holdsMoreAcross(box);
    return (isDown || isAcross) && box.getClientRects().length > 0 && !box.closest(`.${LEAVING}`);
  });
  return lookedAt(RULE.EveryScrollingBoxHasItsMark, boxes)
    .filter((box) => !box.classList.contains(SCROLL_AREA) || !box.parentElement?.classList.contains(SCROLL_FRAME))
    .map((box) => `34: ${box.className} scrolls with no scroll mark`);
}

/** The display of a thing the style sheet leaves out. */
const NOT_DISPLAYED = 'none';

/** Rule 29: every shape a drawing draws, a line, a box or a path, is inside the drawing's layer of shapes, so that
 * none is drawn over what is around the drawing; a shape its role's look leaves out is not drawn, nor is what a
 * box is filled with, which is only defined there. */
function shapesInsideTheirDrawing(glass: HTMLElement): string[] {
  return [...glass.querySelectorAll<SVGSVGElement>(`.${SHAPES_CLASS}`)].flatMap((layer) => {
    const box = layer.getBoundingClientRect();
    const shapes = [...layer.querySelectorAll(':scope > :not(defs)')];
    const drawn = shapes.filter((shape) => getComputedStyle(shape).display !== NOT_DISPLAYED);
    return lookedAt(RULE.ShapesInsideTheirDrawing, drawn)
      .filter((shape) => !isInside(shape.getBoundingClientRect(), box))
      .map((shape) => `29: a drawing's ${shape.getAttribute('class') ?? shape.tagName} stands outside its drawing`);
  });
}

/** The cell a run of a drawing's text is centered across; none for text standing a character a column. */
function centeredCell(node: Node): HTMLElement | null {
  const cell = node.parentElement?.closest(`.${CENTERED_CELL_CLASS}`);
  return cell instanceof HTMLElement ? cell : null;
}

/** A drawing's layer of shapes as measured: its box and the size of a character's cell across and down. */
type LayerCells = { box: DOMRect; across: number; down: number };

/** Text a drawing shows that is not blank, where it is drawn: a character standing in its own column, or a value
 * centered across a cell of a width, from a column of a line. */
type PlacedText = { text: string; line: number; column: number; width: number; isCentered: boolean; drawn: DOMRect };

/** Every text a drawing shows that is not blank, a character at a time, a value centered across its cell whole. */
function placedTexts(drawing: HTMLElement): PlacedText[] {
  const walker = document.createTreeWalker(drawing, NodeFilter.SHOW_TEXT);
  const range = document.createRange();
  const placed: PlacedText[] = [];
  let [line, column] = [0, 0];
  let lastCell: HTMLElement | null = null;
  for (let node = walker.nextNode(); node; node = walker.nextNode()) {
    const cell = centeredCell(node);
    if (cell) {
      // A cell is placed once, whole, however many text nodes the engine splits its value into.
      if (cell === lastCell) {
        continue;
      }
      lastCell = cell;
      const text = cell.textContent;
      const width = Number(cell.style.getPropertyValue(CELL_WIDTH_TOKEN));
      range.selectNodeContents(cell);
      placed.push({ text, line, column, width, isCentered: true, drawn: range.getBoundingClientRect() });
      column += width;
      continue;
    }
    let offset = 0;
    for (const character of characters(node.textContent ?? '')) {
      const start = offset;
      offset += character.length;
      if (character === '\n') {
        [line, column] = [line + 1, 0];
        continue;
      }
      if (character.trim()) {
        range.setStart(node, start);
        range.setEnd(node, offset);
        const drawn = range.getBoundingClientRect();
        placed.push({ text: character, line, column, width: 1, isCentered: false, drawn });
      }
      column += 1;
    }
  }
  return placed;
}

/** Whether a text stands off its place on the layer of shapes: its middle off its line's middle down, and across its
 * left off its column, or a centered value's middle off its cell's middle. */
function isOffItsPlace(placed: PlacedText, { box, across, down }: LayerCells): boolean {
  const { drawn, line, column, width } = placed;
  const offAcross = placed.isCentered
    ? drawn.left + drawn.width * HALF - (box.left + (column + width * HALF) * across)
    : drawn.left - (box.left + column * across);
  return Math.abs(drawn.top + drawn.height * HALF - (box.top + (line + HALF) * down)) > 1 || Math.abs(offAcross) > 1;
}

/** The problems of a drawing's cursor outlines: a text on an outline's line inside its span across whose whole line is
 * not inside the outline, such as a value the outline is half a line below; an outline may reach past the line, to the
 * rules over and under its cell. */
function cursorOutlineProblems(layer: SVGSVGElement, placed: PlacedText[], { box, down }: LayerCells): string[] {
  const outlines = [...layer.querySelectorAll(`.${roleClass(RoleValues.Cursor)}`)].map((outline) =>
    outline.getBoundingClientRect(),
  );
  return outlines.flatMap((outline) => {
    const line = Math.floor((outline.top + outline.height * HALF - box.top) / down);
    const inSpan = (text: PlacedText) => {
      const middle = text.drawn.left + text.drawn.width * HALF;
      return text.line === line && middle > outline.left && middle < outline.right;
    };
    const isOutside = ({ drawn }: PlacedText) => {
      const middle = drawn.top + drawn.height * HALF;
      return middle - down * HALF < outline.top - 1 || middle + down * HALF > outline.bottom + 1;
    };
    const outside = placed.filter(inSpan).filter(isOutside);
    return outside.map((text) => `30: the cursor's outline on a drawing's line ${line + 1} misses "${text.text}"`);
  });
}

/** The problems of the glass's line heights: each line height its elements take (a tab's, a drawing's, a list's) that
 * is not a whole number of pixels, which an engine may round so that its text drifts from what is measured from it. */
function fractionalLineProblems(glass: HTMLElement): string[] {
  const heights = new Set(all(glass, '*').map((element) => parseFloat(getComputedStyle(element).lineHeight)));
  return [...heights]
    .filter((height) => !Number.isNaN(height) && !Number.isInteger(height))
    .map((height) => `30: lines on the glass are ${height}px tall, not a whole number of pixels`);
}

/** The problems of a drawing's line height: one the layer of shapes does not share. */
function lineHeightProblems(drawing: HTMLElement, { down }: LayerCells): string[] {
  const height = parseFloat(getComputedStyle(drawing).lineHeight);
  return Math.abs(height - down) > SAME_EDGE
    ? [`30: a drawing's lines are ${height}px tall, its shapes' ${down}px`]
    : [];
}

/** Rule 30: every run of a drawing's text stands on its own line and column of the drawing's layer of shapes, its
 * middle on its line's middle, so that each row's label and each cell's value sit between the lines drawn around them
 * from the top of the drawing to its foot; a value centered across its cell stands on the cell's middle (4324 A); every
 * line on the glass is a whole number of pixels tall and a drawing's as tall as its shapes' lines, so that no web
 * engine's rounding moves its text off its shapes; and the cursor's outline encloses the text of its cell. */
function textOnItsShapes(glass: HTMLElement): string[] {
  return [...fractionalLineProblems(glass), ...all(glass, `.${CHARACTER_GRID}`).flatMap(textOnDrawingsShapes)];
}

/** Rule 30 on one drawing. */
function textOnDrawingsShapes(drawing: HTMLElement): string[] {
  const layer = drawing.querySelector<SVGSVGElement>(`:scope > .${SHAPES_CLASS}`);
  if (!layer) {
    return [];
  }
  const box = layer.getBoundingClientRect();
  const lines = Number(layer.style.getPropertyValue('--lines'));
  const columns = Number(layer.style.getPropertyValue('--columns'));
  if (!lines || !columns) {
    return [];
  }
  const cells: LayerCells = { box, across: box.width / columns, down: box.height / lines };
  const placed = lookedAt(RULE.TextOnItsShapes, placedTexts(drawing));
  const off = placed.find((text) => isOffItsPlace(text, cells));
  const offProblem = off
    ? [`30: "${off.text}" on a drawing's line ${off.line + 1} stands off its place among the lines`]
    : [];
  return [...lineHeightProblems(drawing, cells), ...offProblem, ...cursorOutlineProblems(layer, placed, cells)];
}

/** What an element that draws each character as itself says of its ligatures: none joins letters, and contextual
 * alternates, which join nothing, stay. */
const NO_LIGATURES = 'no-common-ligatures no-discretionary-ligatures no-historical-ligatures';

/** Rule 37: every element of the page, a box to type into as every other, draws each character as itself, never
 * joined with the next into one sign, so that "ff" typed shows two letters; each kind of element that would join them
 * is named once. */
export function charactersDrawnAlone(): string[] {
  const joining = new Set(
    lookedAt(RULE.CharactersDrawnAlone, all(document.body, '*'))
      .filter((element) => getComputedStyle(element).fontVariantLigatures !== NO_LIGATURES)
      // A drawing's shapes are SVG elements, whose class is read as an attribute.
      .map((element) => element.getAttribute('class') || element.tagName),
  );
  return [...joining].map((kind) => `37: ${kind} joins characters into ligatures`);
}

/** How the engine writes a background's lines. */
const LINES = 'repeating-linear-gradient';
/** The panes of the glass, each with one layer of the LCD's lines over all it shows; and what is drawn on them as a box
 * or a fill, a button and a tab among them. */
const PANES = [
  GLASS_STACK,
  `${DROPDOWN}:not(.top-bar-dropdown)`,
  'sidebar-glass',
  SIDEBAR_HEADING,
  PAGE_CAPTION,
  CLOCK,
  DRAG_BLOCK,
].map((pane) => `.${pane}`);
const FILLED_THINGS = `.tab, .bar-button:not(.${TOP_BAR} *), .box, .scroll-box, .${FIELD}, .table-row:not(.top-bar-dropdown *), .arrange-grid > *, .${SUBWINDOW}, .page-legend`;

/** What is wrong with a pane's layer of lines: it draws none, does not cover its pane, or is under a part of it. */
function lineLayerProblem(pane: HTMLElement): string | null {
  const layer = getComputedStyle(pane, '::after');
  const isDrawn = layer.backgroundImage.startsWith(LINES) && layer.content !== 'none';
  const isCovering =
    layer.position === 'absolute' &&
    parseFloat(layer.width) >= pane.clientWidth - 1 &&
    parseFloat(layer.height) >= pane.clientHeight - 1;
  const highest = Math.max(0, ...[...pane.children].map((part) => Number(getComputedStyle(part).zIndex) || 0));
  if (!isDrawn) {
    return 'draws no lines';
  }
  return isCovering && Number(layer.zIndex) > highest ? null : 'has lines that are not over all it shows';
}

/** Rule 42: the LCD's fine lines show through everything on the glass: each pane has its layer of them over all it
 * shows, and every box, button, tab, row and cell is in such a pane. */
function linesShowThroughEverything(): string[] {
  const isShown = (element: HTMLElement) => element.getClientRects().length > 0 && !element.closest(`.${LEAVING}`);
  const panes = all(document.body, PANES.join(', ')).filter(isShown);
  const bare = panes.flatMap((pane) => {
    const problem = lineLayerProblem(pane);
    return problem === null ? [] : [`42: ${pane.className} ${problem}`];
  });
  const outside = lookedAt(RULE.LinesShowThrough, all(document.body, FILLED_THINGS))
    .filter((thing) => isShown(thing) && !panes.some((pane) => pane.contains(thing)))
    .map((thing) => `42: ${thing.className} is on no pane with lines`);
  return [...new Set([...bare, ...outside])];
}

/** The least room between the boxes of two of Arrange's cells beside or under each other, in pixels. */
const LEAST_APART = 6;

/** Rule 46: the boxes of Arrange's cells are apart: each has at least half the room between two boxes round it, a clear
 * edge of its own place, so that no box touches the next. */
function cellsStandApart(glass: HTMLElement): string[] {
  const cells = lookedAt(RULE.CellsStandApart, all(glass, '.arrange-grid > [data-target], .track-header'));
  return cells
    .filter((cell) => {
      const { borderTopWidth, borderRightWidth, borderBottomWidth, borderLeftWidth } = getComputedStyle(cell);
      const edges = [borderTopWidth, borderRightWidth, borderBottomWidth, borderLeftWidth];
      return edges.some((edge) => parseFloat(edge) < LEAST_APART * HALF);
    })
    .map((cell) => `46: "${cell.textContent}" is not apart from the boxes beside it`);
}

/** The least size of a text on a page, in pixels. */
const LEAST_TEXT = 14;

/** Rule 47: no text of a page's glass, its legend included, is smaller than a person with weak sight reads, at the page's
 * own size or larger; a character fitted to one cell is measured by the text around it. */
function textLargeEnough(glass: HTMLElement): string[] {
  const page = glass.closest<HTMLElement>(`.${GLASS_STACK}`);
  const isSmaller = page !== null && Number(getComputedStyle(page).getPropertyValue('--glass-scale')) < 1;
  if (isSmaller || !glass.querySelector(`.${GLASS_PAGE}`)) {
    return [];
  }
  const worded = all(glass, `*:not(.${ONE_CELL})`).filter((element) =>
    [...element.childNodes].some((node) => node.nodeType === Node.TEXT_NODE && node.textContent?.trim()),
  );
  const small = lookedAt(RULE.TextLargeEnough, worded).filter(
    (element) => parseFloat(getComputedStyle(element).fontSize) < LEAST_TEXT,
  );
  return [...new Set(small.map((element) => `47: "${element.textContent}" is under ${LEAST_TEXT} pixels`))];
}

/** The least contrast a value's ink must have against what it stands on to be read, as the web's guidelines ask of
 * large text. */
const LEAST_CONTRAST = 3;

/** A color's red, green and blue, from 0 to `CHANNEL_TOP`, and its opacity, from 0 to 1, as the engine writes them. */
type Rgba = { red: number; green: number; blue: number; opacity: number };
const CHANNEL_TOP = 255;

/** The web's relative luminance (its accessibility guidelines' definition): a channel at or under the linear limit is
 * divided by the slope, one over it raised by the power after the offset; the channels weighed by how bright each
 * looks; and the flare a screen adds to both colors a contrast compares. */
const LINEAR_LIMIT = 0.03928;
const LINEAR_SLOPE = 12.92;
const GAMMA_OFFSET = 0.055;
const GAMMA_POWER = 2.4;
const RED_WEIGHT = 0.2126;
const GREEN_WEIGHT = 0.7152;
const BLUE_WEIGHT = 0.0722;
const FLARE = 0.05;

function rgba(color: string): Rgba {
  const [red = 0, green = 0, blue = 0, opacity = 1] = color.match(/[\d.]+/g)?.map(Number) ?? [];
  return { red, green, blue, opacity };
}

/** A color's relative luminance, painted over another where it lets that through. */
function luminance(color: Rgba, under: Rgba): number {
  const channel = (part: 'red' | 'green' | 'blue') => {
    const mixed = (color[part] * color.opacity + under[part] * (1 - color.opacity)) / CHANNEL_TOP;
    return mixed <= LINEAR_LIMIT ? mixed / LINEAR_SLOPE : ((mixed + GAMMA_OFFSET) / (1 + GAMMA_OFFSET)) ** GAMMA_POWER;
  };
  return RED_WEIGHT * channel('red') + GREEN_WEIGHT * channel('green') + BLUE_WEIGHT * channel('blue');
}

function contrast(color: string, background: string): number {
  const under = rgba(background);
  const [one, other] = [luminance(rgba(color), under), luminance(under, under)];
  return (Math.max(one, other) + FLARE) / (Math.min(one, other) + FLARE);
}

/** Rule 18: the value of the field under the cursor reads against the cursor's row: its number's ink, and its gauge's,
 * which its lit segments take whole, stand out from the row's fill. */
export function cursorValueReads(glass: HTMLElement): string[] {
  const row = glass.querySelector<HTMLElement>(`.field.${CURSOR}, .pair > .field-cell.${CURSOR}`);
  const value = row?.querySelector<HTMLElement>('.value, .cell-text');
  if (!row || !value) {
    return [];
  }
  lookedAt(RULE.CursorValueReads, [value]);
  const background = getComputedStyle(row).backgroundColor;
  const label = row.closest(`.${FIELD}`)?.querySelector('.label')?.textContent ?? '';
  const problems: string[] = [];
  if (value.textContent.trim() && contrast(getComputedStyle(value).color, background) < LEAST_CONTRAST) {
    problems.push(`18: ${label}'s value does not read under the cursor`);
  }
  const gauge = value.querySelector<HTMLElement>(`.${GAUGE}`);
  if (gauge && contrast(getComputedStyle(gauge).color, background) < LEAST_CONTRAST) {
    problems.push(`18: ${label}'s gauge does not read under the cursor`);
  }
  return problems;
}

/** The rules that looked at nothing when they were last run, such as the piano roll's on a page that has none. */
export function idleRules(): number[] {
  return [...idle];
}

/** What breaks the rules, each problem by its rule's number, the region first where it is the sidebar or the top bar. */
export function brokenRules(): string[] {
  Object.values(RULE).forEach((rule) => idle.add(rule));
  const glass = shownGlass();
  const sidebar = document.querySelector<HTMLElement>('.sidebar');
  if (!glass || !sidebar) {
    return ['the glass or the sidebar is not shown'];
  }
  // The sidebar's cursor stands in its list, which an empty mode leaves with nothing to stand on.
  const list = sidebar.querySelector<HTMLElement>(`.${SIDEBAR_LIST}`) ?? sidebar;
  const everywhere = (region: HTMLElement, cursorRegion: HTMLElement, fewestCursors: number) => [
    ...nothingOverlapsOrRunsPast(region),
    ...tablesTouch(region),
    ...cutNamesCarryTheirWhole(region),
    ...foldMarksAsTallAsLetters(region),
    ...oneCursor(cursorRegion, fewestCursors),
  ];
  const onSidebar = everywhere(sidebar, list, LIST_FEWEST_CURSORS).map((problem) => `sidebar: ${problem}`);
  const topBar = document.querySelector<HTMLElement>(`.${TOP_BAR}`);
  const onTopBar = topBar
    ? [
        ...nothingOverlapsOrRunsPast(topBar),
        ...cutNamesCarryTheirWhole(topBar),
        ...topBarButtonsLevel(topBar),
        ...topBarIconsOneSize(topBar),
      ].map((problem) => `top bar: ${problem}`)
    : [];
  const drawn = [
    ...drawingsSitInOneGrid(glass),
    ...charactersFitOneCell(glass),
    ...scrollMarksClear(glass),
    ...drumsPartedOnce(glass),
    ...bottomsMeet(sidebar),
    ...topsMeet(sidebar),
  ];
  // The glass shows the keys' cursor only while the keys are on the page: neither in the sidebar nor on the top bar.
  const isKeysOnPage = !sidebar.dataset.keysIn && !document.querySelector(`.${TOP_BAR} .${CURSOR}`);
  const onGlass = everywhere(glass, glass, isKeysOnPage ? MOST_CURSORS : 0);
  const across = [
    ...firstButtonOverGlass(),
    ...clockOverGlass(),
    ...stripsLineUp(sidebar),
    ...statusEndsTheStrip(),
    ...circlesTakeTheirColors(sidebar),
  ];
  return [
    ...rowsAlign(glass),
    ...pickerMarksAlign(glass),
    ...columnsMeasure(glass),
    ...tableColumnsWholePixels(glass),
    ...firstRowOnFirstLine(glass),
    ...fieldsAboveDrawing(glass),
    ...boxesHaveHeadings(glass),
    ...drawingFillsItsBox(glass),
    ...buttonsClearOfLegend(glass),
    ...legendKeysWhole(glass),
    ...stepsBoxCloses(glass),
    ...cursorValueReads(glass),
    ...onGlass,
    ...drawn,
    ...onSidebar,
    ...onTopBar,
    ...across,
    ...dialogTabsWhole(),
    ...tabRowsShowTheirEnds(),
    ...chevronsInTheMargin(),
    ...chevronsLevelWithTheirRow(),
    ...chevronArrowsInView(),
    ...tablePartsRowsLevel(),
    ...marksShowOnlyForWhatIsHeld(),
    ...everyScrollingBoxHasItsMark(),
    ...scrollBoxesEndOnWholeLines(glass),
    ...cursorsRowWhole(),
    ...valuesWholeAcross(glass),
    ...sidebarEndsOnWholeRow(sidebar),
    ...shapesInsideTheirDrawing(glass),
    ...textOnItsShapes(glass),
    ...charactersDrawnAlone(),
    ...linesShowThroughEverything(),
    ...cellsStandApart(glass),
    ...textLargeEnough(glass),
    ...artworkClearOfText(glass),
    ...tabsDrawnAsTabs(),
    ...remarksOverLegend(glass),
    ...legendInPlace(glass),
    ...acrossMarkBetweenGridAndLegend(glass),
    ...wordsApart(),
    ...drawingsAsTallAsTheirLines(glass),
    ...picturesInTheirRoom(),
  ];
}

/** How many characters of a drawing name it in a problem. */
const DRAWING_NAME_LENGTH = 40;

/** What a drawing as tall as its own lines has wrong, none where it is right. */
function heightFaults(drawing: HTMLElement): string[] {
  const { lineHeight, fontSize } = getComputedStyle(drawing);
  const lines = drawing.textContent.split('\n').length;
  const valueSize = getComputedStyle(drawing.closest('.tab-box') ?? drawing).fontSize;
  const isEditedRow = drawing.classList.contains(`lines-${LineKindValues.EditedRow}`);
  return [
    ...(drawing.clientHeight < lines * parseFloat(lineHeight) - SAME_EDGE
      ? [`is ${drawing.clientHeight} pixels tall, less than its ${lines} lines`]
      : []),
    ...(isEditedRow && parseFloat(fontSize) < parseFloat(valueSize) - SAME_EDGE
      ? [`is in type of ${fontSize}, smaller than a setting's value`]
      : []),
  ];
}

/** Rule 52: a drawing whose lines are not chosen for the room, such as a groove's cells or a scale's notes, is as tall
 * as its lines, however little room the window leaves it; and the row a setting is edited as is in type as large as a
 * setting's value. */
function drawingsAsTallAsTheirLines(glass: HTMLElement): string[] {
  const drawings = all(glass, `.${CHARACTER_GRID}`).filter((drawing) => !drawing.closest('.tab-box.drawing'));
  return lookedAt(RULE.DrawingsAsTallAsTheirLines, drawings).flatMap((drawing) => {
    const name = drawing.textContent.trim().slice(0, DRAWING_NAME_LENGTH);
    return heightFaults(drawing).map((fault) => `52: the drawing "${name}" ${fault}`);
  });
}

/** The least room added between two words in the label type, whose own space is narrow, as a share of its size. */
const LEAST_WORD_SPACING = 0.15;

/** Rule 51: wherever the label type is used, its words have room added between them, so that a name such as "lead 2 5"
 * is never read as "lead 25". */
function wordsApart(): string[] {
  const inLabelType = all(document.body, '*')
    .filter((element) =>
      [...element.childNodes].some(
        (node) => node.nodeType === Node.TEXT_NODE && node.textContent?.trim().includes(' '),
      ),
    )
    .filter(isInLabelType);
  return lookedAt(RULE.WordsApart, inLabelType)
    .filter((element) => {
      const { wordSpacing, fontSize } = getComputedStyle(element);
      return parseFloat(wordSpacing) < parseFloat(fontSize) * LEAST_WORD_SPACING;
    })
    .map((element) => `51: the words of "${element.textContent}" have no room added between them`);
}

/** What a clip's picture has wrong in the room its clip has for it, none where it is right. */
function pictureFaults(picture: HTMLElement): string[] {
  const cell = picture.closest<HTMLElement>('.clip-cell');
  const [line, name] = ['.line', '.name'].map((part) => cell?.querySelector(part)?.getBoundingClientRect());
  if (!cell || !line || !name) {
    return ['is in no clip that has a name'];
  }
  const own = picture.getBoundingClientRect();
  const outer = cell.getBoundingClientRect();
  const lowest = cell.querySelector('.passes')?.getBoundingClientRect().top ?? outer.bottom - cell.clientTop;
  const height = String(picture.computedStyleMap().get('height'));
  return [
    ...(own.top < line.bottom - SAME_EDGE ? ['covers the line of the name'] : []),
    ...(own.bottom > lowest + SAME_EDGE ? ['covers what is under it, or the border'] : []),
    ...(own.right > outer.right - cell.clientLeft ? ['covers the border at its right'] : []),
    ...(isOneEdge([own.left, name.left]) ? [] : ['does not start where the name does']),
    ...(height.includes('%') ? [`has a share of a box as its height, ${height}`] : []),
  ];
}

/** Rule 53: the picture of each clip, on the grid and on the pointer, is whole in the room its own clip has for it, under
 * its name's line and inside its border, and its first step starts where the name does; its height is a length and no
 * share of a box. It measures the engine the tours run in alone: another version of it may draw a share of a grid's row
 * otherwise, which is why the height's kind is checked beside the picture's place. */
function picturesInTheirRoom(): string[] {
  return lookedAt(RULE.PicturesInTheirRoom, all(document.body, '.clip-cell > .clip-picture')).flatMap((picture) => {
    const name = picture.closest('.clip-cell')?.querySelector('.name')?.textContent;
    return pictureFaults(picture).map((fault) => `53: the picture of the clip ${name} ${fault}`);
  });
}

/** How much of its height a tab's upper left corner is cut by. */
const TAB_CUT = 0.3;

/** Where in the corner cut from a tab a point well inside the cut is, as a share of the cut from its outer edges. */
const INSIDE_CUT = 0.25;

/** A point in the corner cut from a tab. */
export function pointInCut(tab: HTMLElement): [x: number, y: number] {
  const { left, top, height } = tab.getBoundingClientRect();
  const inside = height * TAB_CUT * INSIDE_CUT;
  return [left + inside, top + inside];
}

/** The tab shown right after a tab, none where a gap or the row's end is after it. */
function tabRightAfter(tab: HTMLElement): HTMLElement | null {
  const next = tab.nextElementSibling;
  const isRightAfter =
    next instanceof HTMLElement && next.getClientRects().length > 0 && !next.classList.contains('group-start');
  return isRightAfter ? next : null;
}

/** Whether a tab continues into the corner cut from the next: its fill is there, and a press there is not the next's;
 * and whether a tab with no other right after it ends at its own right edge. */
function isJoinedToNext(tab: HTMLElement): boolean {
  const next = tabRightAfter(tab);
  const corner = getComputedStyle(tab, '::after');
  if (!next) {
    return corner.content === 'none';
  }
  const isFilled = corner.content !== 'none' && corner.backgroundColor === getComputedStyle(tab).backgroundColor;
  return isFilled && document.elementFromPoint(...pointInCut(next))?.closest('.tab') !== next;
}

/** Rule 48: one line runs under every row of tabs, a page's and a dialog's, from the row's left edge to its right,
 * across the gaps between its groups; every tab's upper left corner is cut by its share of the tab's height; and the
 * tab right before another continues into the corner cut from it. */
function tabsDrawnAsTabs(): string[] {
  const rows = all(document.body, `.${TAB_ROW}`).filter((row) => row.getClientRects().length > 0);
  return rows.flatMap((row) => {
    const lined = row.closest<HTMLElement>('.tabs-and-marks') ?? row;
    const line = getComputedStyle(lined, '::after');
    const isLined = isOneEdge([parseFloat(line.width), lined.clientWidth]) && parseFloat(line.height) > 0;
    const shown = lookedAt(RULE.TabsDrawnAsTabs, all(row, '.tab')).filter((tab) => tab.getClientRects().length > 0);
    const apart = shown
      .filter((tab) => !isJoinedToNext(tab))
      .map((tab) => `48: the tab ${tab.textContent} does not end as a card before or behind the next`);
    const uncut = shown
      .filter((tab) => {
        const cut = getComputedStyle(tab, '::before');
        return ![cut.width, cut.height].every((side) => isOneEdge([parseFloat(side), tab.offsetHeight * TAB_CUT]));
      })
      .map((tab) => `48: the corner of the tab ${tab.textContent} is not cut by ${TAB_CUT} of its height`);
    return [...(isLined ? [] : ['48: no line runs under a whole row of tabs']), ...uncut, ...apart];
  });
}

/** Where the legend's line was last seen on each page, by the page's path and the size of the glass and its type. */
const legendTops = new Map<string, number>();

/** Rule 54: the legend's line is at one place on a page wherever the page's cursor is, on each of its tabs, while the
 * glass and its type have the same size; and the legend is as tall as the longest legend of the page's places, a line
 * at least, and no taller. */
export function legendInPlace(glass: HTMLElement): string[] {
  const [legend] = lookedAt(RULE.LegendStaysInPlace, all(glass, '.page-legend'));
  if (!legend) {
    return [];
  }
  const { top, bottom } = legend.getBoundingClientRect();
  const path = document.querySelector(`.${PATH}`)?.textContent ?? '';
  const page = [path, glass.clientWidth, glass.clientHeight, getComputedStyle(legend).fontSize].join(' ');
  const was = legendTops.get(page) ?? top;
  legendTops.set(page, top);
  const line = lineOf(legend);
  const lowest = Math.max(
    top + line,
    ...all(legend, `.page-legend-key, .${LEGEND_ROOM}`).map((part) => part.getBoundingClientRect().bottom),
  );
  const isRoomUsed = bottom - lowest < line * HALF;
  return [
    ...(isOneEdge([was, top]) ? [] : [`54: the legend's line moved from ${was} to ${top}`]),
    ...(isRoomUsed ? [] : ['54: the legend has a line that no legend of the page fills']),
  ];
}

/** Rule 55: the scroll mark across Arrange, where it is shown, is as far over the legend's line as it is under the
 * grid. */
function acrossMarkBetweenGridAndLegend(glass: HTMLElement): string[] {
  const [grid, legend] = ['.arrange-grid', '.page-legend'].map((part) => glass.querySelector(part));
  if (!grid || !legend) {
    return [];
  }
  return lookedAt(RULE.AcrossMarkBetweenGridAndLegend, all(glass, `.arrange-frame > .${ACROSS_MARK}`))
    .map((mark) => mark.getBoundingClientRect())
    .filter((mark) => mark.height > 0)
    .map((mark) => [mark.top - grid.getBoundingClientRect().bottom, legend.getBoundingClientRect().top - mark.bottom])
    .filter((gaps) => !isOneEdge(gaps))
    .map((gaps) => `55: the mark across the grid is ${gaps.join(' and ')} pixels from the grid and the legend's line`);
}

/** Rule 49: a page's remarks end one line of text over the legend's line, at the page's left edge, but in the panel under a
 * page's tiles, which has them under its settings. */
function remarksOverLegend(glass: HTMLElement): string[] {
  const legend = glass.querySelector('.page-legend')?.getBoundingClientRect();
  if (!legend) {
    return [];
  }
  return lookedAt(RULE.RemarksOverLegend, all(glass, `.page-remarks:not(.${PART_PANEL} *)`))
    .filter((remarks) => remarks.textContent !== '')
    .filter((remarks) => {
      const { left, bottom } = remarks.getBoundingClientRect();
      const isLineOver = isOneEdge([legend.top - bottom, lineOf(remarks)]);
      return !isLineOver || !isOneEdge([left, legend.left]);
    })
    .map((remarks) => `49: the remark ${remarks.textContent} is not one line over the legend's line`);
}

/** Rule 36: a page's picture printed under the glass, where it is shown, covers no text of the page, so that it never
 * covers a field (UX-96). */
function artworkClearOfText(glass: HTMLElement): string[] {
  const artwork = glass.querySelector<HTMLElement>(`.${ARTWORK_CLASS}:not([data-unseen])`);
  if (!artwork) {
    return [];
  }
  lookedAt(RULE.ArtworkClearOfText, [artwork]);
  const own = artwork.getBoundingClientRect();
  const range = document.createRange();
  // An area that scrolls cuts the picture off at its edges, so that it covers nothing outside it.
  const area = artwork.parentElement?.closest(`.${SCROLL_AREA}`) ?? glass;
  const texts = document.createTreeWalker(area, NodeFilter.SHOW_TEXT);
  const covered: string[] = [];
  for (let text = texts.nextNode(); text; text = texts.nextNode()) {
    range.selectNodeContents(text);
    const isOutside = !artwork.contains(text);
    if (isOutside && text.textContent?.trim() && [...range.getClientRects()].some((box) => overlaps(box, own))) {
      covered.push(`36: the page's picture covers "${text.textContent}"`);
    }
  }
  return covered;
}

/** The tab box's size, the place of the page's buttons under it, and each field's place, by its label, for rule 5. */
export function fieldBoxes(): object {
  const glass = shownGlass();
  const buttons = glass?.querySelector('.page-buttons')?.getBoundingClientRect();
  const box = glass?.querySelector('.tab-box')?.getBoundingClientRect();
  const fields = [...(glass?.querySelectorAll<HTMLElement>('.field') ?? [])].map(
    (field): [string, { left: number; top: number }] => {
      const place = field.getBoundingClientRect();
      return [field.querySelector('.label')?.textContent ?? '', { left: place.left, top: place.top }];
    },
  );
  return {
    tab_box: box ? { width: box.width, height: box.height } : null,
    buttons: buttons ? { left: buttons.left, top: buttons.top } : null,
    fields: Object.fromEntries(fields),
  };
}
