// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
// The layout rules, each a few lines that read the real boxes of what the person sees and say what breaks it; the test
// door runs them on the glass and on the sidebar. Rule 4, that the regions and the glass are the same rectangles on
// every page, is checked by comparing the boxes the door's `Stop` gives at each stop; rule 5, that nothing moves
// from tab to tab or as a value steps, by comparing the boxes `fieldBoxes` gives before and after; and rule 37, that
// no characters join, once a text is typed into a dialog's box.
import {
  BUTTON_STACK,
  CHARACTER_GRID,
  CLOCK,
  CONTEXT_BAR,
  CONTEXT_CELL,
  CURSOR,
  CUT_TEXT,
  DROPDOWN,
  GAUGE,
  GLASS_PAGE,
  GLASS_STACK,
  LEGEND_KEY,
  PART_PANEL,
  SET_NAME,
  SIDEBAR_LIST,
  SONG_BUTTON,
  STATUS,
  SUBWINDOW,
  TABS_AND_BUTTONS,
  TEMPO_BUTTON,
  TOP_BAR,
} from '../classNames';
import { RoleValues, UiLightStateValues } from '../generated/descriptions';
import { ARTWORK_CLASS } from '../widgets/Artwork';
import { BOX_BUTTONS } from '../widgets/BoxButtons';
import { LEGEND_LINE, LEGEND_ROOM } from '../shell/Legend';
import { SETTINGS_WINDOW, UNSEEN_TAB } from '../shell/Subwindow';
import { characters } from '../widgets/characters';
import { CELL_WIDTH_TOKEN, CENTERED_CELL_CLASS, SHAPES_CLASS, cellDots, roleClass } from '../widgets/Drawing';
import { EMPTY_PLACE } from '../widgets/FieldColumn';
import { isSeen, shownGlass } from '../shell/shownGlass';
import { TEXT_LINES } from '../widgets/FieldRow';
import { FOLD_MARK } from '../widgets/MarkedText';
import { PANEL_HEAD } from '../widgets/PartPanel';
import { PART_TILE, TILE_CELL, TILE_HEAD, TILE_LABEL, TILE_SETTINGS, TILE_TYPE } from '../widgets/PartTiles';
import { DOTS_FROM_LEFT, DOTS_FROM_TOP, DRAWN_NAME, ENDS_THERE } from '../widgets/SceneShapes';
import { FULL_CHANNEL, HALF, channelsOf } from '../widgets/sheet';
import type { Channels } from '../widgets/sheet';
import {
  ACROSS_MARK,
  COLUMN_HEADING,
  COLUMN_ROW,
  ENDS_ANYWHERE,
  FIELD,
  OVERFLOWS,
  PATTERN_ROW,
  RUN_AREA,
  SCROLL_AREA,
  SCROLL_FRAME,
  SCROLL_MARK,
  SET_CLOSER,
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
  PageBesideSidebar: 11,
  BarsShareTheirEdges: 13,
  TopBarFillsItsWidth: 14,
  ContextButtonsLineUp: 15,
  DialogTabsWhole: 16,
  FieldsAboveDrawing: 17,
  CursorValueReads: 18,
  RollFillsItsBox: 19,
  ButtonsClearOfLegend: 20,
  CharactersFitOneCell: 22,
  ScrollMarksClear: 23,
  TabRowsShowTheirEnds: 24,
  ChevronsClearOfText: 25,
  ChevronsLevelWithTheirRow: 26,
  TablePartsLevel: 27,
  MarksOnlyForWhatIsHeld: 28,
  ShapesInsideTheirDrawing: 29,
  TextOnItsShapes: 30,
  PickerMarksAlign: 32,
  TopBarButtonsLevel: 33,
  LegendKeysWhole: 35,
  ArtworkClearOfText: 36,
  ScrollBoxesEndOnWholeLines: 38,
  FirstRowOnFirstLine: 39,
  CursorsRowWhole: 40,
  TableColumnsWholePixels: 41,
  SidebarEndsOnWholeRow: 43,
  TopBarIconsOneSize: 44,
  StatusOverNoButton: 45,
  TextLargeEnough: 47,
  TabsDrawnAsTabs: 48,
  RemarksOverFoot: 49,
  ValuesWholeAcross: 50,
  DrawingsAsTallAsTheirLines: 52,
  PicturesInTheirRoom: 53,
  LegendStaysInPlace: 54,
  AcrossMarkBetweenGridAndLegend: 55,
  ChevronArrowsInView: 56,
  BoxesHaveHeadings: 57,
  FoldMarksAsTallAsLetters: 58,
  PartBarsLight: 59,
  LinesBetweenTilesAlike: 60,
  TrackNamesOverClipNames: 61,
  CursorAndPlayingToldApart: 62,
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

/** The width of each text measured in each font, cached: each measure has the engine lay out the whole page. */
const measuredWidths = new Map<string, number>();

/** A text's whole width in an element's font, laid out on one line, whatever box it is in: a measure WebKit's
 * scrollWidth does not give of a text it cuts with an ellipsis. */
function widthInFontOf(element: HTMLElement, text: string): number {
  const style = getComputedStyle(element);
  // Each part of the font by itself: the engine gives the whole font as no text while its ligatures are off.
  const font = {
    fontFamily: style.fontFamily,
    fontSize: style.fontSize,
    fontStyle: style.fontStyle,
    fontWeight: style.fontWeight,
    letterSpacing: style.letterSpacing,
    textTransform: style.textTransform,
    fontFeatureSettings: style.fontFeatureSettings,
  };
  const key = JSON.stringify([font, text]);
  const width = measuredWidths.get(key) ?? layOutWidth(font, text);
  measuredWidths.set(key, width);
  return width;
}

/** The width a text has when the engine lays it out in a font, on one line and out of sight. */
function layOutWidth(font: Partial<CSSStyleDeclaration>, text: string): number {
  const measure = document.createElement('span');
  measure.textContent = text;
  Object.assign(measure.style, font, { position: 'absolute', visibility: 'hidden', whiteSpace: 'pre' });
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

/** What only takes room on the glass: a column hidden whole, and the look of a tab or a choice that a dialog does not
 * show. */
const NOT_DRAWN = `[hidden], .${UNSEEN_TAB}`;

/** Every element of a region a selector names that is drawn. */
function all(region: HTMLElement, selector: string): HTMLElement[] {
  return [...region.querySelectorAll<HTMLElement>(selector)].filter((element) => !element.closest(NOT_DRAWN));
}

const SETTINGS_ROWS = '.column-row';
const SETTINGS_COLUMNS = `${SETTINGS_ROWS} .column`;
/** The columns that show every value whole: not those of a line of fields over a drawing, which cuts a long name. */
const WHOLE_COLUMNS = `${SETTINGS_ROWS}:not(.header) .column`;
/** The columns in a window of settings, which share its room. */
const SHARING_COLUMNS = `.${SETTINGS_WINDOW} .columns > .column`;
/** The columns as wide as a half or the whole of their row, whatever their settings are. */
const ROW_WIDE_COLUMNS = `${SETTINGS_ROWS}:is(.halves, .whole) .column`;
/** The columns of settings that a tile shows. */
const TILE_COLUMNS = '.tile-columns > .column';
/** The gap between a line of fields and the drawing under it, in pixels: none, since the drawing starts with a blank
 * line of its own. */
const HEADER_GAP = 0;

/** A field where the cursor stands on it: its whole line. */
export const FIELD_PLACE = '.field[data-target]';

/** The parts of a column's rows that share an edge: what they are, and which edge. */
type AlignedParts = { selector: string; name: string; edge: 'left' | 'right' };
const LABELS: AlignedParts = { selector: `.${FIELD} > .label`, name: 'labels', edge: 'left' };
const VALUES: AlignedParts = { selector: `.${FIELD} > .value > :first-child`, name: 'values', edge: 'left' };
const NUMBERS: AlignedParts = {
  selector: '.value > .gauge-text > :first-child',
  name: "gauges' numbers",
  edge: 'right',
};
const UNITS: AlignedParts = { selector: '.value > .gauge-text > .unit', name: "gauges' units", edge: 'left' };
const ALIGNED_PARTS: AlignedParts[] = [LABELS, VALUES, NUMBERS, UNITS];

/** Rule 1: every label in a column of settings starts at one left edge; every value starts at one left edge; and every
 * gauge's number ends at one right edge, and its unit starts at one left edge. */
function rowsAlign(glass: HTMLElement): string[] {
  return all(glass, `:is(${SETTINGS_COLUMNS}, ${TILE_COLUMNS})`).flatMap((column, at) =>
    ALIGNED_PARTS.filter(({ selector, edge }) => {
      const aligned = lookedAt(RULE.RowsAlign, all(column, selector));
      return !isOneEdge(aligned.map((element) => element.getBoundingClientRect()[edge]));
    }).map(({ name, edge }) => `1: the ${name} of column ${at + 1} have different ${edge} edges`),
  );
}

/** Rule 32: every picker mark of a settings page's column stands at one place, the column's right, whatever other mark
 * stands before it. */
function pickerMarksAlign(glass: HTMLElement): string[] {
  return all(glass, SETTINGS_COLUMNS).flatMap((column, at) => {
    const rights = lookedAt(RULE.PickerMarksAlign, all(column, '.field .picker-mark')).map(
      (mark) => mark.getBoundingClientRect().right,
    );
    return isOneEdge(rights) ? [] : [`32: the picker marks of column ${at + 1} stand at different places`];
  });
}

/** Rule 33: the set's name, the clock, the song's buttons and every other button of the top bar have one top and one
 * bottom, so that all are one height on one line. */
function topBarButtonsLevel(bar: HTMLElement): string[] {
  const buttons = all(bar, `.${SET_NAME}, .${CLOCK}, .bar-button, .${SONG_BUTTON}, .${TEMPO_BUTTON}`);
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

/** The dots a pixel is drawn with across on the screens the window is drawn for. */
const DOTS_A_PIXEL = 2;

/** Rule 44: every icon of the top bar is as tall as the first, its top and its left on a whole dot, so that each is
 * drawn sharp. */
function topBarIconsOneSize(bar: HTMLElement): string[] {
  const icons = all(bar, '.icon');
  const tall = icons.at(0)?.getBoundingClientRect().height ?? 0;
  const isWhole = (edge: number) =>
    Math.abs(edge * DOTS_A_PIXEL - Math.round(edge * DOTS_A_PIXEL)) < LEAST_PART * DOTS_A_PIXEL;
  return lookedAt(RULE.TopBarIconsOneSize, icons)
    .filter((icon) => {
      const { left, top, height } = icon.getBoundingClientRect();
      return height !== tall || !isWhole(top) || !isWhole(left);
    })
    .map((icon) => {
      const { left, top, height } = icon.getBoundingClientRect();
      const action = icon.closest<HTMLElement>('[data-action]')?.dataset.action ?? '';
      return `44: ${action}'s icon, ${height} tall at ${left}, ${top}, is not ${tall} tall on whole dots`;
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
 * the gap between them beside it, or down to its least in a window of settings, or less where its row is set closer, or
 * more in a box as wide as a half or the whole of its row, and its content shows whole in it. */
function columnsMeasure(glass: HTMLElement): string[] {
  return all(glass, WHOLE_COLUMNS).flatMap((column, at) => {
    const cell = cellWidth(column);
    const style = getComputedStyle(column);
    const cells = (part: string) => Number(style.getPropertyValue(`--${part}-cells`));
    const measure = (cells('label') + cells('value')) * cell;
    const isSetCloser = column.closest(`[${SET_CLOSER}]`) !== null;
    const least = column.matches(SHARING_COLUMNS) ? (cells('label') + cells('least-value')) * cell : measure;
    return lookedAt(RULE.ColumnsMeasure, all(column, `.${FIELD}`)).flatMap((row) => {
      const room = roomAcross(row) - parseFloat(getComputedStyle(row).columnGap);
      const isNoWider = column.matches(ROW_WIDE_COLUMNS) || room - measure <= 1;
      const isNoNarrower = isSetCloser || least - room <= 1;
      const isMeasured = isNoWider && isNoNarrower;
      const isWhole = isMeasured && isLabelClear(row) && all(row, '.value, .value *').every(isShownWhole);
      return isWhole ? [] : [`2: "${row.textContent}" in column ${at + 1} has ${room} pixels, not ${measure}`];
    });
  });
}

/** The things that are inside no area of the region that contains more than it shows, where they may be out of
 * sight. */
function clearOfScrolling(things: HTMLElement[], region: HTMLElement): HTMLElement[] {
  const areas = all(region, `.${SCROLL_AREA}`).filter((area) => holdsMoreDown(area) || holdsMoreAcross(area));
  return things.filter((thing) => !areas.some((area) => area !== thing && area.contains(thing)));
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

/** The part of an element's box that is in view, cut to every area that scrolls around it. */
function placeInView(element: HTMLElement): DOMRect {
  let place = element.getBoundingClientRect();
  let area = element.parentElement?.closest(`.${SCROLL_AREA}`);
  while (area) {
    const room = area.getBoundingClientRect();
    const [left, top] = [Math.max(place.left, room.left), Math.max(place.top, room.top)];
    const [right, bottom] = [Math.min(place.right, room.right), Math.min(place.bottom, room.bottom)];
    place = new DOMRect(left, top, Math.max(right - left, 0), Math.max(bottom - top, 0));
    area = area.parentElement?.closest(`.${SCROLL_AREA}`);
  }
  return place;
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
  const pointedAt = clearOfScrolling(all(region, `[data-target], [data-action], .${SCROLL_AREA}`), region);
  const placed = lookedAt(RULE.NothingOverlaps, pointedAt).map((element) => ({
    element,
    place: element.getBoundingClientRect(),
  }));
  const outside = placed
    .filter(({ place }) => !isInside(place, box))
    .map(({ element }) => `3: "${element.textContent}" runs past its region`);
  const overlapping = placed.flatMap(({ element, place }, at) =>
    placed
      .slice(at + 1)
      .filter((other) => overlaps(place, other.place))
      .filter((other) => !element.contains(other.element) && !other.element.contains(element))
      .map((other) => `3: "${element.textContent}" overlaps "${other.element.textContent}"`),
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

/** An element's box; none where it is not on the page. */
const boxShown = (selector: string) => document.querySelector(selector)?.getBoundingClientRect();

/** Rule 11: the page's glass is just right of the open sidebar, the two of one height, and the sidebar's list, or what
 * the page shows while the sidebar is closed, starts on the edge that the llama's button does. */
function pageBesideSidebar(): string[] {
  const [sidebar, page] = [boxShown('.sidebar'), boxShown(`.${GLASS_STACK}`)];
  const [shown, llama] = [shownGlass()?.querySelector(`.${GLASS_PAGE}`)?.getBoundingClientRect(), boxShown('.llama')];
  const list = boxShown(`.${SIDEBAR_LIST}`);
  if (!page || !shown || !llama) {
    return [];
  }
  if (!sidebar || !list) {
    const starts: [string, number[]][] = [["the page does not start on the llama's edge", [llama.left, shown.left]]];
    return unevenEdges(lookedAt(RULE.PageBesideSidebar, starts)).map((problem) => `11: ${problem}`);
  }
  const edges: [string, number[]][] = [
    ['the sidebar and the page start on different lines', [sidebar.top, page.top]],
    ['the sidebar and the page end on different lines', [sidebar.bottom, page.bottom]],
    ['the page does not start where the sidebar ends', [sidebar.right, page.left]],
    ["the sidebar's list does not start on the llama's edge", [llama.left, list.left]],
  ];
  return unevenEdges(lookedAt(RULE.PageBesideSidebar, edges)).map((problem) => `11: ${problem}`);
}

/** The edges that are to be one and are not, each with what is wrong with it and where they are. */
function unevenEdges(edges: [string, number[]][]): string[] {
  return edges.filter(([, both]) => !isOneEdge(both)).map(([problem, both]) => `${problem}: ${both.join(', ')}`);
}

/** Rule 13: the top bar's first button and the llama start on one edge, and the top bar's last button and the context
 * bar's squares end on one. */
function barsShareTheirEdges(): string[] {
  const [first, last] = ['first', 'last'].map((at) => boxShown(`.${TOP_BAR} > .button-bar:${at}-child`));
  const [llama, square] = [boxShown('.llama'), boxShown(`.${BUTTON_STACK}:last-child`)];
  if (!first || !last || !llama || !square) {
    return [];
  }
  const edges: [string, number[]][] = [
    ["the top bar's first button and the llama start on different edges", [first.left, llama.left]],
    ["the top bar's last button and the squares end on different edges", [last.right, square.right]],
  ];
  return unevenEdges(lookedAt(RULE.BarsShareTheirEdges, edges)).map((problem) => `13: ${problem}`);
}

/** Rule 14: the top bar's last button ends as far from the bar's right end as its first starts from its left end. */
function topBarFillsItsWidth(): string[] {
  const bar = boxShown(`.${TOP_BAR}`);
  const [first, last] = ['first', 'last'].map((at) => boxShown(`.${TOP_BAR} > .button-bar:${at}-child`));
  if (!bar || !first || !last) {
    return [];
  }
  const rooms = lookedAt(RULE.TopBarFillsItsWidth, [first.left - bar.left, bar.right - last.right]);
  return isOneEdge(rooms) ? [] : [`14: the top bar has ${rooms.join(' and ')} pixels at its ends`];
}

/** Rule 15: the llama's button, the things' buttons after it and the stacks of buttons are on one line and of one
 * height; the things' buttons are of one width, and each is one gap from the one before, the first from the llama. */
function contextButtonsLineUp(): string[] {
  const boxes = (selector: string) => all(document.body, selector).map((element) => element.getBoundingClientRect());
  const cells = lookedAt(RULE.ContextButtonsLineUp, boxes(`.${CONTEXT_CELL}`));
  const [bar, llama] = [document.querySelector<HTMLElement>(`.${CONTEXT_BAR}`), boxShown('.llama')];
  const stacks = boxes(`.${BUTTON_STACK}`);
  if (!bar || !llama) {
    return [];
  }
  const gap = parseFloat(getComputedStyle(bar).columnGap);
  const problems = unevenEdges([
    ['the buttons start on different lines', [llama, ...cells, ...stacks].map((box) => box.top)],
    ['the buttons end on different lines', [llama, ...cells, ...stacks].map((box) => box.bottom)],
    ['the buttons are of different widths', cells.map((box) => box.width)],
    [
      'the buttons are different gaps apart',
      [gap, ...pairs([llama, ...cells]).map(([one, next]) => next.left - one.right)],
    ],
  ]);
  return problems.map((problem) => `15: ${problem}`);
}

/** Rule 45: the status, where one is told, is in the middle of the page's part of the window, covers no button and no
 * play button but the legend's keys, and is cut only where it is as wide as what the page shows. */
function statusOverNoButton(): string[] {
  const status = document.querySelector<HTMLElement>(`.${GLASS_STACK} > .${STATUS}`);
  const [page, glass] = [boxShown(`.${GLASS_STACK}`), shownGlass()];
  if (!status || !page || !glass) {
    return [];
  }
  lookedAt(RULE.StatusOverNoButton, [status]);
  const told = status.getBoundingClientRect();
  const covered = all(document.body, '[data-action], .play-button').filter(
    (button) => button.closest(`.${LEGEND_LINE}`) === null && isSeen(button) && overlaps(placeInView(button), told),
  );
  const isCut = all(status, `.${CUT_TEXT}`).some((text) => text.scrollWidth > text.clientWidth + SAME_EDGE);
  const room = page.right - parseFloat(getComputedStyle(glass).paddingRight) - told.right;
  const problems: [boolean, string][] = [
    [!isInside(told, page), 'the status runs past the page'],
    [!isOneEdge([told.left - page.left, page.right - told.right]), 'the status is not in the middle of the page'],
    [covered.length > 0, `the status covers ${covered.map((button) => button.dataset.action).join(', ')}`],
    [isCut && room > SAME_EDGE, `the status is cut with ${room} pixels left before the page's edge`],
  ];
  return problems.filter(([isBroken]) => isBroken).map(([, problem]) => `45: ${problem}`);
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
function scrollBoxesEndOnWholeLines(): string[] {
  const areas = all(document.body, `.${SCROLL_FRAME}:not([${ENDS_ANYWHERE}]) > .${SCROLL_AREA}`);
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
 * shows, so that a page, a list or a dropdown that opens on a row past its foot shows that row uncut; not on a glass
 * under the one shown, whose rows nobody sees. */
function cursorsRowWhole(): string[] {
  const shown = shownGlass();
  const cursors = all(document.body, `.${SCROLL_AREA} .${CURSOR}`).flatMap((row) => {
    const area = row.closest<HTMLElement>(`.${SCROLL_AREA}`);
    const isOnTop = [null, shown].includes(row.closest<HTMLElement>('.glass'));
    const isShown = isOnTop && row.getClientRects().length > 0 && !row.closest(`.${UNSEEN_TAB}`);
    return area && isShown && holdsMoreDown(area) ? [{ row, area }] : [];
  });
  return lookedAt(RULE.CursorsRowWhole, cursors).flatMap(({ row, area }) => {
    const [place, room] = [row.getBoundingClientRect(), area.getBoundingClientRect()];
    const cut = Math.max(room.top - place.top, place.bottom - room.bottom);
    const words = `40: the cursor's row "${row.textContent}" is cut by the area that scrolls it, by ${cut.toFixed(1)}px`;
    return cut <= ROW_EDGE ? [] : [words];
  });
}

/** Rule 50: a value of a settings page's column ends, with its marks, inside the area that scrolls it, so that no value
 * is cut at the area's right edge; and a row of a tile's settings, its marks with it, and the mark of a part's type ends
 * inside the tile, where a value too long for it is cut with "…". */
function valuesWholeAcross(glass: HTMLElement): string[] {
  const lines = all(glass, `${SETTINGS_COLUMNS} > .${FIELD}`);
  const shown = lines.filter((line) => line.getClientRects().length > 0);
  const inAreas = lookedAt(RULE.ValuesWholeAcross, shown).flatMap((field) => {
    const area = field.closest<HTMLElement>(`.${SCROLL_AREA}`);
    return endPast(field, boxOfShown([field]).right, area);
  });
  const parts = all(glass, `${TILE_COLUMNS} > .${FIELD}, ${TILE_COLUMNS} > .${FIELD} .picker-mark`);
  const inTiles = parts.flatMap((part) =>
    endPast(part, part.getBoundingClientRect().right, part.closest<HTMLElement>(`.${TILE_SETTINGS}`)),
  );
  const marks = lookedAt(RULE.ValuesWholeAcross, all(glass, `.${TILE_TYPE} > .picker-mark`));
  const ofTypes = marks.flatMap((mark) =>
    endPast(mark, mark.getBoundingClientRect().right, mark.closest<HTMLElement>(`.${TILE_TYPE}`)),
  );
  return [...inAreas, ...inTiles, ...ofTypes];
}

/** The problem of a thing whose right end is past the area it is in; none where it ends inside. */
function endPast(element: HTMLElement, right: number, area: HTMLElement | null): string[] {
  const past = area ? right - area.getBoundingClientRect().right : 0;
  const words = element.closest(`.${FIELD}`)?.textContent ?? element.textContent;
  return past > SAME_EDGE ? [`50: "${words}" ends ${Math.round(past)}px past the area it is in`] : [];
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

/** Rule 17: the drawing under a page's fields is at least a line below them, as on every edit panel: a scale's, a draw's;
 * a header's fields, as over a pattern's drawing, directly above it. */
function fieldsAboveDrawing(glass: HTMLElement): string[] {
  return all(glass, `.tab-body + .${CHARACTER_GRID}`).flatMap((drawing) => {
    const settings = drawing.previousElementSibling;
    const fields = [...(settings?.querySelectorAll('.field') ?? [])].map((field) => field.getBoundingClientRect());
    const [first] = fields;
    if (!first) {
      return [];
    }
    const isHeader = settings?.querySelector('.column-row.header') !== null;
    const line = isHeader ? HEADER_GAP : first.height;
    const lowest = Math.max(...lookedAt(RULE.FieldsAboveDrawing, fields).map((field) => field.bottom));
    const gap = drawing.getBoundingClientRect().top - lowest;
    return gap < line - SAME_EDGE ? [`17: the drawing is ${gap} pixels under the fields, less than ${line}`] : [];
  });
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

/** Rule 19: a pattern's piano roll, which alone has buttons of boxes under it, fills its tab box: its last line of text
 * ends within one line of the box's bottom inside its padding, a taller glass drawing more pitches. */
function drawingFillsItsBox(glass: HTMLElement): string[] {
  const drawing = glass.querySelector<HTMLElement>(`.tab-box.drawing > .${CHARACTER_GRID}`);
  const box = drawing?.parentElement;
  const isRoll = glass.querySelector(`.${BOX_BUTTONS}`) !== null;
  if (!isRoll || !drawing || !box || drawing.textContent.trim() === '') {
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

/** Rule 35: every key of the legend shows its keys and its whole title inside the glass, none cut, with "…" or without,
 * nor past the glass's foot (3622 A). */
function legendKeysWhole(glass: HTMLElement): string[] {
  const style = getComputedStyle(glass);
  const box = glass.getBoundingClientRect();
  const [left, top] = [box.left + parseFloat(style.paddingLeft), box.top + parseFloat(style.paddingTop)];
  const right = box.right - parseFloat(style.paddingRight);
  const room = new DOMRect(left, top, right - left, box.bottom - parseFloat(style.paddingBottom) - top);
  return lookedAt(RULE.LegendKeysWhole, all(glass, `.${LEGEND_KEY}`))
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
  const shown = (selector: string) =>
    clearOfScrolling(all(glass, selector), glass).filter((element) => element.getClientRects().length > 0);
  const marks = shown(SCROLL_MARKS);
  const targets = shown('[data-target]');
  return lookedAt(RULE.ScrollMarksClear, marks).flatMap((mark, at) =>
    [...marks.slice(at + 1), ...targets]
      .filter((other) => !other.contains(mark) && !mark.contains(other))
      .filter((other) => overlaps(mark.getBoundingClientRect(), gridPlace(other)))
      .map((other) => `23: "${mark.textContent}" overlaps "${other.textContent}"`),
  );
}

/** Why a row of tabs' chevron is not seen: it is not what a person sees at its middle, or a target or text row beside
 * the row, as a dialog's list, overlaps it; none where it is seen. */
function unseenBecause(mark: HTMLElement, row: HTMLElement): string | null {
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
  const rows = [...top.querySelectorAll<HTMLElement>(`.${TAB_ROW}`)].filter((row) => row.getClientRects().length > 0);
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

/** The rows of whole items on the page, whose ends show chevrons. */
function rowsOfWholeItems(): HTMLElement[] {
  return [...document.querySelectorAll<HTMLElement>(`.${TAB_ROW}, .${COLUMN_ROW}, .${PATTERN_ROW}`)];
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

/** The columns of a row of a page's boxes that are in a box. */
const BOXED_COLUMNS = `.column.box:not(.${EMPTY_PLACE})`;

/** Rule 57: every column of a page's boxes has a heading, but those of the first row, where none of them has one: they
 * name the page's thing or choose its type; and but one of a single setting, whose label names it. */
function boxesHaveHeadings(glass: HTMLElement): string[] {
  const hasHeading = (column: HTMLElement) => column.querySelector(`.${COLUMN_HEADING}`) !== null;
  const hasSingleSetting = (column: HTMLElement) => all(column, `.${FIELD}`).length === 1;
  const rows = all(glass, SETTINGS_ROWS).map((row) => all(row, BOXED_COLUMNS));
  const [first = [], ...others] = rows;
  const headed = [...(first.some(hasHeading) ? first : []), ...others.flat()];
  return lookedAt(RULE.BoxesHaveHeadings, headed)
    .filter((column) => !hasHeading(column) && !hasSingleSetting(column))
    .map((column) => `57: the box of "${column.querySelector(`.${FIELD}`)?.textContent}" has no heading`);
}

/** Rule 27: a table drawn in parts, as Help's keys list, stands each shown part's rows on the same lines as the first
 * shown part's, its heading row included. */
function tablePartsRowsLevel(): string[] {
  return all(document.body, '.table.in-parts').flatMap((table) => {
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

/** What an area that scrolls contains that a person sees, as against its blank room: a column's heading, a text area's
 * lines and the panel of a part's settings, whose outline ends at its foot, among them. */
const HELD_THINGS = `[data-target], .table-row, .field, .${COLUMN_HEADING}, .${CHARACTER_GRID}, .${TEXT_LINES}, .${PART_PANEL}`;

/** Rule 28: every area's scroll mark, the tab box's, a boxed list's, the sidebar list's and every other, shows only
 * where something it holds stands past its room, never for blank lines alone. */
function marksShowOnlyForWhatIsHeld(): string[] {
  const frames = all(document.body, `.${SCROLL_FRAME}[${OVERFLOWS}]`).filter(
    (frame) => frame.getClientRects().length > 0,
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

/** Every text of a drawing's lines that is not blank, a character at a time, a value centered across its cell whole. */
function placedTexts(drawing: HTMLElement): PlacedText[] {
  const isOfLines = (node: Node) => node.parentElement?.closest(`.${DRAWN_NAME}`) === null;
  const walker = document.createTreeWalker(drawing, NodeFilter.SHOW_TEXT, (node) =>
    isOfLines(node) ? NodeFilter.FILTER_ACCEPT : NodeFilter.FILTER_REJECT,
  );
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

/** The problems of the names beside what a drawing draws: one whose line's middle is not at the dot it names a thing at,
 * or whose end there is not. */
function nameProblems(drawing: HTMLElement, { box, across, down }: LayerCells): string[] {
  const dots = cellDots();
  const isOff = (name: HTMLElement) => {
    const drawn = name.getBoundingClientRect();
    const [fromLeft, fromTop] = [DOTS_FROM_LEFT, DOTS_FROM_TOP].map((token) =>
      Number(name.style.getPropertyValue(token)),
    ) as [number, number];
    const end = name.classList.contains(ENDS_THERE) ? drawn.right : drawn.left;
    const offAcross = end - (box.left + (fromLeft / dots.across) * across);
    const offDown = drawn.top + drawn.height * HALF - (box.top + (fromTop / dots.down) * down);
    return Math.abs(offAcross) > 1 || Math.abs(offDown) > 1;
  };
  return all(drawing, `.${DRAWN_NAME}`)
    .filter(isOff)
    .map((name) => `30: the name "${name.textContent}" stands off its place in a drawing`);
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
 * from the top of the drawing to its foot; a name beside what it draws is at the dot the drawing gives it; a value
 * centered across its cell is on the cell's middle (4324 A); every line on the glass is a whole number of pixels tall
 * and a drawing's as tall as its shapes' lines, so that no web engine's rounding moves its text off its shapes; and the
 * cursor's outline encloses the text of its cell. */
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
  return [
    ...lineHeightProblems(drawing, cells),
    ...offProblem,
    ...nameProblems(drawing, cells),
    ...cursorOutlineProblems(layer, placed, cells),
  ];
}

/** What an element that draws each character as itself says of its ligatures: none joins letters, and contextual
 * alternates, which join nothing, stay. */
const NO_LIGATURES = 'no-common-ligatures no-discretionary-ligatures no-historical-ligatures';

/** Rule 37: every element of the page, a box to type into as every other, draws each character as itself, never
 * joined with the next into one sign, so that "ff" typed shows two letters; each kind of element that would join them
 * is named once. */
export function charactersDrawnAlone(): string[] {
  const joining = new Set(
    all(document.body, '*')
      .filter((element) => getComputedStyle(element).fontVariantLigatures !== NO_LIGATURES)
      // A drawing's shapes are SVG elements, whose class is read as an attribute.
      .map((element) => element.getAttribute('class') || element.tagName),
  );
  return [...joining].map((kind) => `37: ${kind} joins characters into ligatures`);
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

/** A color's relative luminance, painted over another where it lets that through. */
function luminance(color: Channels, under: Channels): number {
  const channel = (part: 'red' | 'green' | 'blue') => {
    const mixed = (color[part] * color.opacity + under[part] * (1 - color.opacity)) / FULL_CHANNEL;
    return mixed <= LINEAR_LIMIT ? mixed / LINEAR_SLOPE : ((mixed + GAMMA_OFFSET) / (1 + GAMMA_OFFSET)) ** GAMMA_POWER;
  };
  return RED_WEIGHT * channel('red') + GREEN_WEIGHT * channel('green') + BLUE_WEIGHT * channel('blue');
}

function contrast(color: string, background: string): number {
  const under = channelsOf(background);
  const [one, other] = [luminance(channelsOf(color), under), luminance(under, under)];
  return (Math.max(one, other) + FLARE) / (Math.min(one, other) + FLARE);
}

/** Rule 18: the value of the field under the cursor reads against the cursor's row: its number's ink, and its gauge's,
 * which its lit segments take whole, stand out from the row's fill. */
export function cursorValueReads(glass: HTMLElement): string[] {
  const row = glass.querySelector<HTMLElement>(`.field.${CURSOR}`);
  const value = row?.querySelector<HTMLElement>('.value');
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
  if (!glass) {
    return ['the glass is not shown'];
  }
  const everywhere = (region: HTMLElement, cursorRegion: HTMLElement, fewestCursors: number) => [
    ...nothingOverlapsOrRunsPast(region),
    ...tablesTouch(region),
    ...cutNamesCarryTheirWhole(region),
    ...foldMarksAsTallAsLetters(region),
    ...oneCursor(cursorRegion, fewestCursors),
  ];
  // The sidebar's cursor is in its list, which an empty mode leaves with nothing for it to be on.
  const list = sidebar?.querySelector<HTMLElement>(`.${SIDEBAR_LIST}`);
  const onSidebar =
    sidebar && list
      ? [...everywhere(sidebar, list, LIST_FEWEST_CURSORS), ...sidebarEndsOnWholeRow(sidebar)].map(
          (problem) => `sidebar: ${problem}`,
        )
      : [];
  const topBar = document.querySelector<HTMLElement>(`.${TOP_BAR}`);
  const onTopBar = topBar
    ? [
        ...nothingOverlapsOrRunsPast(topBar),
        ...cutNamesCarryTheirWhole(topBar),
        ...topBarButtonsLevel(topBar),
        ...topBarIconsOneSize(topBar),
      ].map((problem) => `top bar: ${problem}`)
    : [];
  const drawn = [...drawingsSitInOneGrid(glass), ...charactersFitOneCell(glass), ...scrollMarksClear(glass)];
  // The page shows the keys' cursor only while the keys are on it: not in the sidebar or on a bar.
  const isOnBars = document.querySelector(`:is(.${TOP_BAR}, .${CONTEXT_BAR}) .${CURSOR}`) !== null;
  const isKeysOnPage = !sidebar?.dataset.keysIn && !isOnBars;
  const onGlass = everywhere(glass, glass, isKeysOnPage ? MOST_CURSORS : 0);
  const across = [
    ...pageBesideSidebar(),
    ...barsShareTheirEdges(),
    ...topBarFillsItsWidth(),
    ...contextButtonsLineUp(),
    ...statusOverNoButton(),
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
    ...scrollBoxesEndOnWholeLines(),
    ...cursorsRowWhole(),
    ...valuesWholeAcross(glass),
    ...shapesInsideTheirDrawing(glass),
    ...textOnItsShapes(glass),
    ...textLargeEnough(glass),
    ...artworkClearOfText(glass),
    ...tabsDrawnAsTabs(),
    ...remarksOverFoot(glass),
    ...partBarsLight(glass),
    ...linesBetweenTilesAlike(glass),
    ...legendInPlace(glass),
    ...acrossMarkBetweenGridAndLegend(glass),
    ...drawingsAsTallAsTheirLines(glass),
    ...picturesInTheirRoom(),
    ...trackNamesOverClipNames(),
    ...cursorAndPlayingToldApart(),
  ];
}

/** How many characters of a drawing name it in a problem. */
const DRAWING_NAME_LENGTH = 40;

/** What a drawing as tall as its own lines has wrong, none where it is right. */
function heightFaults(drawing: HTMLElement): string[] {
  const { lineHeight } = getComputedStyle(drawing);
  const lines = drawing.textContent.split('\n').length;
  return drawing.clientHeight < lines * parseFloat(lineHeight) - SAME_EDGE
    ? [`is ${drawing.clientHeight} pixels tall, less than its ${lines} lines`]
    : [];
}

/** Rule 52: a drawing whose lines are not chosen for the room, such as a groove's cells or a scale's notes, is as tall
 * as its lines, however little room the window leaves it. */
function drawingsAsTallAsTheirLines(glass: HTMLElement): string[] {
  const drawings = all(glass, `.${CHARACTER_GRID}`).filter((drawing) => !drawing.closest('.tab-box.drawing'));
  return lookedAt(RULE.DrawingsAsTallAsTheirLines, drawings).flatMap((drawing) => {
    const name = drawing.textContent.trim().slice(0, DRAWING_NAME_LENGTH);
    return heightFaults(drawing).map((fault) => `52: the drawing "${name}" ${fault}`);
  });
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

/** The left edge of an element. */
function leftOf(element: Element): number {
  return element.getBoundingClientRect().left;
}

/** Rule 61: on Arrange, a track's name and its instrument's name start where the names of the track's clips do. */
function trackNamesOverClipNames(): string[] {
  const clips = all(document.body, '.arrange-grid > .clip-cell.playable');
  return all(document.body, '.arrange-grid > .track-header:not(.add)').flatMap((header) => {
    const under = clips.filter((clip) => isOneEdge([leftOf(clip), leftOf(header)]));
    const clipNames = lookedAt(
      RULE.TrackNamesOverClipNames,
      under.flatMap((clip) => all(clip, '.name')),
    );
    const names = all(header, '.name, .instrument');
    return names
      .filter((name) => clipNames.some((clipName) => !isOneEdge([leftOf(name), leftOf(clipName)])))
      .map((name) => `61: the track's ${name.textContent} does not start where its clips' names do`);
  });
}

/** The lights of a scene or a clip that plays, until it stops. */
const PLAYING_LIGHTS: readonly string[] = [
  UiLightStateValues.Playing,
  UiLightStateValues.Looping,
  UiLightStateValues.QueuedToStop,
];

/** What a scene's or a clip's box of Arrange shows of its state: whether the cursor is on it and whether it plays. */
function stateOfBox(box: HTMLElement): string {
  const cursor = box.classList.contains(CURSOR) ? 'under the cursor' : 'not under the cursor';
  return `${cursor}, ${PLAYING_LIGHTS.includes(box.dataset.state ?? '') ? 'playing' : 'not playing'}`;
}

/** How a box of Arrange is drawn: its fill, and the lines and the glow round it. */
function lookOfBox(box: HTMLElement): string {
  const { backgroundColor, boxShadow } = getComputedStyle(box, '::before');
  return `${backgroundColor} ${boxShadow}`;
}

/** Rule 62: on Arrange, two boxes of a scene or a clip never look the same where one is under the cursor or plays and
 * the other does not. */
function cursorAndPlayingToldApart(): string[] {
  const boxes = lookedAt(RULE.CursorAndPlayingToldApart, all(document.body, '.arrange-grid > .playable'));
  const stateOfLook = new Map(boxes.map((box) => [lookOfBox(box), stateOfBox(box)]));
  return boxes
    .filter((box) => stateOfLook.get(lookOfBox(box)) !== stateOfBox(box))
    .map((box) => `62: a box ${stateOfBox(box)} looks as one ${stateOfLook.get(lookOfBox(box))}`);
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

/** The tab shown right after a tab, none where the row's end is after it. */
function tabRightAfter(tab: HTMLElement): HTMLElement | null {
  const next = tab.nextElementSibling;
  return next instanceof HTMLElement && next.getClientRects().length > 0 ? next : null;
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
    const lined = row.closest<HTMLElement>(`.${TABS_AND_BUTTONS}`) ?? row;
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

/** Where the legend's line was last seen on each page, by the page's visit and its tabs, and the size of the glass and its
 * type. */
const legendTops = new Map<string, number>();

/** Rule 54: the legend's line is at one place on a page wherever the page's cursor is, on each of its tabs, while the
 * glass and its type have the same size; and the legend is as tall as the longest legend of the page's places, a line
 * at least, and no taller. */
function legendInPlace(glass: HTMLElement): string[] {
  const [legend] = lookedAt(RULE.LegendStaysInPlace, all(glass, '.page-legend'));
  if (!legend) {
    return [];
  }
  const { top, bottom } = legend.getBoundingClientRect();
  const tabs = [...glass.querySelectorAll(TAB)].map(titleOf);
  const size = [glass.clientWidth, glass.clientHeight, getComputedStyle(legend).fontSize];
  const page = [glass.dataset.visit, ...tabs, ...size].join(' ');
  const was = legendTops.get(page) ?? top;
  legendTops.set(page, top);
  const line = lineOf(legend);
  const lowest = Math.max(
    top + line,
    ...all(legend, `.${LEGEND_KEY}, .${LEGEND_ROOM}`).map((part) => part.getBoundingClientRect().bottom),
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

/** Whether a page's remarks are in their place: one line of text over the foot of the window of settings they are in, at
 * its left edge, or over the legend's line on the glass. */
function areRemarksInPlace(remarks: HTMLElement, glass: HTMLElement): boolean {
  const inWindow = remarks.closest(`.${SETTINGS_WINDOW} .tab-look`)?.getBoundingClientRect();
  const legend = glass.querySelector('.page-legend')?.getBoundingClientRect();
  const foot = inWindow?.bottom ?? legend?.top;
  const side = inWindow?.left ?? legend?.left;
  if (foot === undefined || side === undefined) {
    return true;
  }
  const { left, bottom } = remarks.getBoundingClientRect();
  return isOneEdge([foot - bottom, lineOf(remarks)]) && isOneEdge([left, side]);
}

/** Rule 49: a page's remarks end one line of text over the foot of what shows the page, at its left edge, but in the
 * panel under a page's tiles, which has them under its settings. */
function remarksOverFoot(glass: HTMLElement): string[] {
  const inWindows = all(document.body, `.${SETTINGS_WINDOW} .page-remarks`);
  return lookedAt(RULE.RemarksOverFoot, [...all(glass, `.page-remarks:not(.${PART_PANEL} *)`), ...inWindows])
    .filter((remarks) => remarks.textContent !== '' && !areRemarksInPlace(remarks, glass))
    .map((remarks) => `49: the remark ${remarks.textContent} is not one line over its foot`);
}

/** The bars that name a page's parts: that of the panel under its tiles, and that of each tab in a tile. */
const PART_BARS = `.${PANEL_HEAD}, .${TILE_CELL} > :is(.${TILE_HEAD}, .${TILE_LABEL})`;

/** Rule 59: the bars that name a page's parts are light, the panel's as its tile's: the words of each are in the ink of
 * the box that it is on, dim in a tile that is dragged. */
function partBarsLight(glass: HTMLElement): string[] {
  const inkOf = (element: Element) => getComputedStyle(element).color;
  return lookedAt(RULE.PartBarsLight, all(glass, PART_BARS))
    .filter((bar) => inkOf(bar) !== inkOf(bar.parentElement ?? glass))
    .map((bar) => `59: the bar ${bar.textContent} is not light`);
}

/** What is drawn round a tile and outside it: its outline, how far this is from its edge, whether the tile is over those
 * beside it, and anything of its own that its style adds. */
function drawnRound(tile: HTMLElement): string {
  const { outline, outlineOffset, boxShadow, zIndex } = getComputedStyle(tile);
  const added = ['::before', '::after'].map((part) => getComputedStyle(tile, part).content);
  return [outline, outlineOffset, boxShadow, zIndex, ...added].join(' ');
}

/** Rule 60: the lines and the gaps between a page's tiles are alike, whichever tile is chosen. */
function linesBetweenTilesAlike(glass: HTMLElement): string[] {
  const drawn = new Set(lookedAt(RULE.LinesBetweenTilesAlike, all(glass, `.${PART_TILE}`)).map(drawnRound));
  return drawn.size <= 1 ? [] : [`60: the tiles have ${drawn.size} kinds of lines round them`];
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

/** The tab box's size and each field's place, by its label, for rule 5; and how tall each tile is, by its title. */
export function fieldBoxes(): object {
  const glass = shownGlass();
  const box = glass?.querySelector('.tab-box')?.getBoundingClientRect();
  const fields = [...(glass?.querySelectorAll<HTMLElement>('.field') ?? [])].map(
    (field): [string, { left: number; top: number }] => {
      const place = field.getBoundingClientRect();
      return [field.querySelector('.label')?.textContent ?? '', { left: place.left, top: place.top }];
    },
  );
  const tiles = [...(glass?.querySelectorAll<HTMLElement>(`.${PART_TILE}`) ?? [])].map((tile): [string, number] => [
    tile.querySelector('.tile-title')?.textContent ?? '',
    tile.getBoundingClientRect().height,
  ]);
  return {
    tab_box: box ? { width: box.width, height: box.height } : null,
    fields: Object.fromEntries(fields),
    tile_heights: Object.fromEntries(tiles),
  };
}
