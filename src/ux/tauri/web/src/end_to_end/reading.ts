// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
// What the tests read of the page once it has painted: its regions, bars, lists, fields, drawings and cursors as the
// person sees them.
import { SECTION_HEADING_CLASS } from '../widgets/PlayHead';
import {
  ABOVE_TABS,
  CHARACTER_GRID,
  CLOCK,
  CURSOR,
  CUT_TEXT,
  DROPDOWN,
  FILTER,
  GLASS_STACK,
  LEAVING,
  PAGE_CAPTION,
  PATH,
  SIDEBAR_HEADING,
  SIDEBAR_LIST,
  STATUS,
  STATUS_SEPARATOR,
  STRIPE,
  SUBWINDOW,
  TOGGLE,
  TOP_BAR,
} from '../classNames';
import { LandingKindValues, type Role, RoleValues } from '../generated/descriptions';
import { targetElement } from '../input';
import { SHADE, UNSEEN_TAB, anchorBox, anchorOf, blockOf, leftEdgeOf, rightEdgeOf } from '../shell/Subwindow';
import { cellDots, roleClass } from '../widgets/Drawing';
import { ACROSS, DRAG_ONTO } from '../widgets/dragMarks';
import { PANEL_HEAD } from '../widgets/PartPanel';
import { TILE_CELL, TILE_TYPE } from '../widgets/PartTiles';
import { HALF } from '../widgets/sheet';
import { characterSize } from '../widgets/room';
import { SCROLL_AREA, SCROLL_BLOCK, SCROLL_MARK, TAB_ROW, boxOfShown } from '../widgets/scrolling';
import {
  CUT,
  TAB,
  chosenTab,
  titleOf,
  brokenRules,
  cutInPath,
  dialogTabsWhole,
  idleRules,
  isInside,
  pairs,
} from './layoutRules';
import { shownGlass } from '../shell/shownGlass';

/** The page's regions, by the names the door reports them under; the glass the person sees is reported beside them. */
const REGIONS = {
  top_bar: `.${TOP_BAR}`,
  sidebar: '.sidebar',
  page: '.page-frame',
  stripe: `.${STRIPE}`,
  glass_stack: `.${GLASS_STACK}`,
  sidebar_list: `.${SIDEBAR_LIST}`,
};

/** How far apart, in the page's pixels, two edges may stand and be one edge: below a device pixel's rounding. */
export const EDGE_GRAIN = 0.5;

/** The words a thing on the page is pointed at by: a tab's title, a field's label or its value where it is a cell of a
 * line of two, a table's cell, a name or the heading of a box that takes a press. */
const WORDS = '.tab-title, .label, .cell-text, .cell, .name, [data-press-target]';

/** The style of an outline drawn as a solid line, and the overflow of a box that cuts off nothing. */
const OUTLINE_SOLID = 'solid';

const OVERFLOW_SHOWN = 'visible';

type Box = { left: number; top: number; width: number; height: number };

export function boxOf(element: Element | null | undefined): Box | null {
  const box = element?.getBoundingClientRect();
  return box ? { left: box.left, top: box.top, width: box.width, height: box.height } : null;
}

function regions(): object {
  const named = Object.entries(REGIONS).map(([name, selector]): [string, Box | null] => [
    name,
    boxOf(document.querySelector(selector)),
  ]);
  return { ...Object.fromEntries(named), glass: boxOf(shownGlass()) };
}

/** The next frame: when its callback ran, before style, layout and paint, and when a message posted from it ran,
 * after them. */
export function painted(): Promise<{ frame: number; end: number }> {
  return new Promise((resolve) =>
    requestAnimationFrame(() => {
      const frame = performance.now();
      const channel = new MessageChannel();
      channel.port1.onmessage = () => {
        resolve({ frame, end: performance.now() });
      };
      channel.port2.postMessage(null);
    }),
  );
}

/** What the type of a part on its tile is pointed at by, after the title of the part's tab. */
const TYPE_OF_TAB = ' type';

/** The words of a thing on the page. */
export function words(element: Element | null | undefined): string | null {
  if (element?.matches(`.${TILE_CELL}`)) {
    return titleOf(element);
  }
  const cellOfType = element?.matches(`.${TILE_TYPE}`) && element.closest(`.${TILE_CELL}`);
  if (cellOfType) {
    return `${titleOf(cellOfType)}${TYPE_OF_TAB}`;
  }
  const named = element?.matches(WORDS) ? element : element?.querySelector(WORDS);
  return named?.textContent ?? null;
}

/** What a press on the page takes: a place, or the heading of a box that takes the presses of one. */
const PRESSABLE = '[data-target], [data-press-target]';

/** The thing a person would point at by its words, in an open dropdown, which stands over everything, then on the
 * glass they see, the line above its tabs after the rest, then in the sidebar; or in the sidebar before the glass, where
 * it is asked. */
export function named(text: string, first: 'glass' | 'sidebar' = 'glass'): HTMLElement | undefined {
  const glass = shownGlass();
  const sidebar = document.querySelector('.sidebar');
  const dropdown = document.querySelector(`.${DROPDOWN}`);
  const regions = [dropdown, ...(first === 'sidebar' ? [sidebar, glass] : [glass, sidebar])];
  const targets = regions.flatMap((region) => [...(region?.querySelectorAll<HTMLElement>(PRESSABLE) ?? [])]);
  const sharing = targets.filter((element) => words(element) === text);
  return sharing.find((element) => !element.closest(`.${ABOVE_TABS}`)) ?? sharing[0];
}

/** The size of the shown glass's type, in pixels, and the layout rules it breaks. */
export function glassType(): object {
  const glass = shownGlass();
  return { size: glass ? Number.parseFloat(getComputedStyle(glass).fontSize) : 0, layout: brokenRules() };
}

/** Every element of the window but a page's sliding away, in the page's order, by its kind, with its box. */
export function parts(): { name: string; box: Box | null }[] {
  const elements = [...document.body.querySelectorAll('*')].filter((each) => !each.closest(`.${LEAVING}`));
  // A drawing's shapes are SVG elements, whose class is read as an attribute.
  return elements.map((each) => ({ name: each.getAttribute('class') ?? each.tagName, box: boxOf(each) }));
}

/** What draws a box of Arrange's grid, inside the margin the box has as its border. */
const DRAWN_BOX = '::before';

/** Whether a style draws an outline: a solid line of some width. */
function hasOutline(style: CSSStyleDeclaration): boolean {
  return style.outlineStyle === OUTLINE_SOLID && Number.parseFloat(style.outlineWidth) > 0;
}

/** Whether a place is marked as where a drag would be dropped and its outline is drawn, round itself or round the box
 * drawn inside its margin: whole inside every box around the place that cuts off what overflows it. */
export function isOutlineDrawn(place: HTMLElement): boolean {
  const [own, drawn] = [getComputedStyle(place), getComputedStyle(place, DRAWN_BOX)];
  const style = hasOutline(own) ? own : drawn;
  const margin = style === own ? 0 : Number.parseFloat(own.borderTopWidth);
  const reach = Number.parseFloat(style.outlineWidth) + Number.parseFloat(style.outlineOffset) - margin;
  const box = place.getBoundingClientRect();
  const isInside = (around: Element) => {
    const room = around.getBoundingClientRect();
    return (
      box.left - reach >= room.left - EDGE_GRAIN &&
      box.right + reach <= room.right + EDGE_GRAIN &&
      box.top - reach >= room.top - EDGE_GRAIN &&
      box.bottom + reach <= room.bottom + EDGE_GRAIN
    );
  };
  const cutting: Element[] = [];
  for (let around = place.parentElement; around; around = around.parentElement) {
    if (getComputedStyle(around).overflow !== OVERFLOW_SHOWN) {
      cutting.push(around);
    }
  }
  return place.classList.contains(DRAG_ONTO) && hasOutline(style) && cutting.every(isInside);
}

/** Whether a move's bar stands on the edge of the place dragged onto that its kind names, after it or before it: its
 * middle nearer that edge than half the place's size, by the place's height for a bar across a row, by its width for
 * a bar down a column. */
export function isBarOnEdge(bar: Element, onto: HTMLElement): boolean {
  const [line, place] = [bar.getBoundingClientRect(), onto.getBoundingClientRect()];
  const [middle, start, size] = bar.classList.contains(ACROSS)
    ? [line.top + line.height * HALF, place.top, place.height]
    : [line.left + line.width * HALF, place.left, place.width];
  const edge = bar.classList.contains(LandingKindValues.After) ? start + size : start;
  return Math.abs(middle - edge) < size * HALF;
}

/** A drawing on the glass that takes the pointer. */
export const DRAWING = `.${CHARACTER_GRID}[data-target]`;

/** The middle of a character of a drawing, by its line and column, where a click on it lands. */
export function characterMiddle(drawing: HTMLElement, [line, column]: [number, number]): [number, number] {
  const [box, cell, style] = [drawing.getBoundingClientRect(), characterSize(drawing), getComputedStyle(drawing)];
  const left = box.left + Number.parseFloat(style.paddingLeft) - drawing.scrollLeft + column * cell.width;
  const top = box.top + Number.parseFloat(style.paddingTop) - drawing.scrollTop + line * cell.height;
  return middleOf({ left, top, width: cell.width, height: cell.height });
}

/** The roles of the lines a drawing draws down at the left of its steps. */
const STEP_LINE_ROLES: Role[] = [RoleValues.StepLine, RoleValues.BeatLine, RoleValues.GroupLine, RoleValues.BarLine];

/** The lines a drawing draws at the left of its steps, each by the column it runs through and the lines of text it
 * runs down from and to. */
export function drawnStepLines(drawing: HTMLElement): { column: number; top: number; bottom: number }[] {
  const dots = cellDots();
  const selector = STEP_LINE_ROLES.map((role) => `.${roleClass(role)}`).join(', ');
  const lines = drawing.querySelectorAll<SVGLineElement>(selector);
  return [...lines].map((line) => {
    const lineAt = (end: string) => Math.floor(Number(line.getAttribute(end)) / dots.down);
    const column = Math.floor(Number(line.getAttribute('x1')) / dots.across);
    return { column, top: lineAt('y1'), bottom: lineAt('y2') };
  });
}

/** The notes a drawing draws as boxes, each by its line and the columns it reaches from and to. */
export function drawnNotes(drawing: HTMLElement): { line: number; left: number; right: number }[] {
  const dots = cellDots();
  const boxes = drawing.querySelectorAll<SVGRectElement>(`.${roleClass(RoleValues.Note)}`);
  return [...boxes].map((box) => {
    const at = (name: string) => Number(box.getAttribute(name));
    const right = (at('x') + at('width')) / dots.across;
    return { line: Math.floor(at('y') / dots.down), left: at('x') / dots.across, right };
  });
}

/** Once every slide on the page has ended, so that what is pointed at or measured stands where it stays; a light's
 * blinking never ends and is not waited for. Presses never wait for it, as a person's never do. Each slide is taken
 * to its end at once, where it stands as when its time runs out, so that the tests wait no slide's time. */
export async function settled(): Promise<void> {
  const slides = document
    .getAnimations()
    .filter((animation) => animation.effect?.getComputedTiming().iterations !== Infinity);
  for (const slide of slides) {
    slide.finish();
  }
  await Promise.all(slides.map((animation) => animation.finished));
}

/** The status over the page, none where nothing is told: its words, the whole of them under the pointer, whether it is
 * a refusal, whether its words are cut, whether the separator stands before it, how far its words end from the
 * strip's right edge, and whether a person sees them, nothing standing over them. */
export function status(): object | null {
  const strip = document.querySelector(`.${PAGE_CAPTION}`);
  const shown = strip?.querySelector(`.${STATUS}`);
  const words = shown?.querySelector<HTMLElement>(`.${CUT_TEXT}`);
  const separator = strip?.querySelector(`.${STATUS_SEPARATOR}`);
  if (!strip || !shown || !words) {
    return null;
  }
  const box = words.getBoundingClientRect();
  return {
    text: words.textContent,
    title: words.title,
    is_refusal: shown.classList.contains('refusal'),
    is_cut: words.scrollWidth > words.clientWidth,
    is_separated: (separator?.getClientRects().length ?? 0) > 0,
    room_after: strip.getBoundingClientRect().right - box.right,
    is_seen: showsAtItsMiddle(words, box),
  };
}

/** The path over the page: the whole of it under the pointer, its texts cut for want of room, and whether its last
 * part, whose page is shown, is cut. */
export function path(): object | null {
  const shown = document.querySelector<HTMLElement>(`.${PAGE_CAPTION} > .${PATH}`);
  if (!shown) {
    return null;
  }
  const { texts, isLastCut } = cutInPath(shown);
  return { title: shown.title, cut: texts, is_last_cut: isLastCut };
}

/** A field on the glass by its label: the value it shows, whether a switch's square is on, and whether the status
 * shows a refusal. */
export function field(label: string): object {
  const rows = [...(shownGlass()?.querySelectorAll('.field') ?? [])];
  const row = rows.find((each) => each.querySelector('.label')?.textContent === label);
  return {
    value: row?.querySelector('.value')?.textContent ?? null,
    is_on: Boolean(row?.querySelector(`.${TOGGLE}.on`)),
    is_refused: document.querySelector('.status.refusal') !== null,
  };
}

/** The words of whatever the cursor is on, on the glass (else of the box of Arrange it stands in, as a half of a track's
 * header does) and in the sidebar, whether the glass's is in view inside the
 * area it scrolls in, where it stands in one, and the sidebar's inside the area its list scrolls in, and what the mode
 * icon under the icons' cursor says under the pointer, where the keys are on the icons; whether the keys are on the
 * group's name, and whether the filter box has the caret. */
export function cursor(): { text: string | null; arrange_cell: object | null; [part: string]: unknown } {
  const row = document.querySelector(`.${SIDEBAR_LIST} .${CURSOR}`);
  const area = row?.closest(`.${SCROLL_AREA}`);
  const isInView = row && area ? isInside(row.getBoundingClientRect(), area.getBoundingClientRect()) : false;
  const mode = document.querySelector<HTMLElement>(`.modes .${CURSOR}`)?.title ?? null;
  const grid = shownGlass()?.querySelector<HTMLElement>('.arrange-grid');
  const cell = grid?.querySelector<HTMLElement>(`.${CURSOR}`);
  const shown = shownGlass()?.querySelector<HTMLElement>(`.${CURSOR}`);
  const shownArea = shown?.closest(`.${SCROLL_AREA}`);
  return {
    text: words(shown) ?? words(shown?.closest(ARRANGE_PLACES)),
    is_in_view: shown && shownArea ? isInside(boxOfShown([shown]), shownArea.getBoundingClientRect()) : true,
    arrange_cell:
      grid && cell
        ? {
            target: cell.dataset.target ?? '',
            text: cell.textContent,
            is_seen: isInside(cell.getBoundingClientRect(), grid.getBoundingClientRect()),
          }
        : null,
    sidebar: words(row),
    is_sidebar_in_view: isInView,
    mode,
    is_in_box: document.activeElement?.classList.contains(FILTER) ?? false,
    top_bar: topBarCursor(),
    foot: document.querySelector<HTMLElement>(`.sidebar-foot .${CURSOR}`)?.dataset.action ?? null,
    page_button: document.querySelector<HTMLElement>(`.page-buttons .${CURSOR}`)?.dataset.action ?? null,
  };
}

/** The titles of the page's own tabs drawn without an icon; the names of a part's tabs in its panel have none. */
function tabsWithoutIcon(): string[] {
  const tabs = shownGlass()?.querySelectorAll<HTMLElement>('.tabs-and-marks .tab') ?? [];
  return [...tabs].filter((tab) => !tab.querySelector('.icon')).map((tab) => tab.textContent);
}

/** Whether an element shows at its middle, nothing drawn over it there. */
function showsAtItsMiddle(element: Element, area: DOMRect): boolean {
  const [x, y] = middle(element);
  const isInArea = x > area.left && x < area.right && y > area.top && y < area.bottom;
  const onTop = isInArea ? document.elementFromPoint(x, y) : null;
  return onTop !== null && element.contains(onTop);
}

/** The top bar's Back to Arrange where it applies; none where it is greyed, on Arrange. */
export function backToArrange(): HTMLElement | null {
  return document.querySelector<HTMLElement>(".top-bar [data-action='BackToArrange']:not(.greyed)");
}

/** How the page area is covered: whether the glass the person sees lies whole inside it, how far the area or that
 * glass is scrolled, how many of Arrange's headers and cells show, the stripe's color, the shown page's part of the
 * path, and Back to Arrange's words under the pointer, empty where it is greyed. */
export function covering(): object {
  const stack = document.querySelector<HTMLElement>(`.${GLASS_STACK}`);
  const glass = shownGlass();
  if (!stack || !glass) {
    return { error: 'the glass is not shown' };
  }
  const area = stack.getBoundingClientRect();
  const arrange = [...document.querySelectorAll('.arrange-grid [data-target]')];
  return {
    is_inside: isInside(glass.getBoundingClientRect(), area),
    scrolled: stack.scrollLeft + stack.scrollTop + glass.scrollLeft + glass.scrollTop,
    arrange_shown: arrange.filter((element) => showsAtItsMiddle(element, area)).length,
    stripe: document.querySelector(`.${STRIPE}`)?.getAttribute('data-page-color') ?? '',
    caption: shownPart(),
    back: backToArrange()?.title ?? '',
  };
}

/** The words of the shown page's part of the path, a space apart; empty on Arrange, whose part stands alone. */
function shownPart(): string {
  const parts = [...document.querySelectorAll(`.${PAGE_CAPTION} .path-part`)];
  const shown = parts.length > 1 ? parts[parts.length - 1] : null;
  return [...(shown?.children ?? [])].map((words) => words.textContent).join(' ');
}

/** What names a column: its heading or first label, or a table's part's first row's first cell. */
export const COLUMN_NAME = '.column-heading, .label, .table-row:not(.heading) .cell';

/** Every button and icon outside the glass that does something when clicked, by its words or its classes, that says
 * nothing under the pointer, a text box not one; then every bar's button that shows no word beside its icon. */
function untitled(): string[] {
  // The path's names are words on a strip of glass, as the sidebar's rows are, which say what they are.
  const glassy = `.glass, .sidebar-glass, .${CLOCK}, .${PAGE_CAPTION}`;
  const clickable = [...document.querySelectorAll<HTMLElement>('[data-action], [data-target]')];
  const silent = clickable
    .filter((element) => !element.closest(glassy) && !(element instanceof HTMLInputElement) && !element.title)
    .map((element) => element.textContent || element.className);
  const wordless = [...document.querySelectorAll<HTMLElement>('.bar-button')]
    .filter((button) => !button.querySelector('.button-word')?.textContent)
    .map((button) => `${button.dataset.action ?? button.className} has no word`);
  // Every button drawn as its icon alone, on the glass too, says what it does under the pointer.
  const iconOnly = clickable
    .filter((element) => element.querySelector('.icon') && !element.innerText.trim() && !element.title)
    .map((element) => `${element.className} is an icon with nothing under the pointer`);
  return [...silent, ...wordless, ...iconOnly];
}

/** What the glass shows: every word on it, the tab chosen, the labels of its fields and table rows, and
 * whether the cursor's row and the first line it opens lie inside the tab box. */
export function shown(): object {
  const glass = shownGlass();
  const tabBox = glass?.querySelector('.tab-frame')?.getBoundingClientRect();
  const cursorRow = glass?.querySelector(`.tab-frame .${CURSOR}`);
  const cursor = cursorRow?.getBoundingClientRect();
  // What the cursor's row opens, such as a draw section's lines, shows its first line under it.
  const opened = cursorRow?.nextElementSibling?.matches(`.${CHARACTER_GRID}`) ? cursorRow.nextElementSibling : null;
  const isOpenedSeen =
    !opened || !cursor || !tabBox || opened.getBoundingClientRect().top + cursor.height <= tabBox.bottom;
  return {
    is_cursor_seen: !cursor || !tabBox || (isInside(cursor, tabBox) && isOpenedSeen),
    text: glass ? pageText(glass) : '',
    chosen: chosenTab(glass),
    labels: [...(glass?.querySelectorAll('.label') ?? [])].map((label) => label.textContent),
  };
}

/** The top bar's things shown, from left to right after the sidebar's mode keys, each by its name (the set's file name,
 * a button's or a part of the song's button's action, the clock) with its box; one that has left the bar as the window
 * narrowed is not shown. */
function topBar(): object[] {
  const things = [...document.querySelectorAll<HTMLElement>(`.${TOP_BAR} :is(.set-name, [data-action], .${CLOCK})`)];
  // A thing without an action by its own class alone, not a mark such as the cursor that it carries for a while.
  const name = (thing: HTMLElement) => thing.dataset.action ?? thing.classList[0];
  const shown = things.filter((thing) => thing.getClientRects().length > 0);
  return shown.map((thing) => ({ name: name(thing), box: boxOf(thing) }));
}

/** The top bar's things shown, whether its stripe is shown, and the glass's color, which its paint roller steps. */
export function topBarShown(): object {
  const stripe = document.querySelector(`.${TOP_BAR} .${STRIPE}`);
  const isStripeShown = (stripe?.getClientRects().length ?? 0) > 0;
  return { things: topBar(), is_stripe_shown: isStripeShown, glass: document.documentElement.dataset.glass };
}

/** The sidebar's heading, the words of its list's rows, its groups' headings left out, and the boxes of its filter box
 * and of the filter box's row. */
export function sidebar(): object {
  const heading = document.querySelector(`.${SIDEBAR_HEADING}`)?.textContent ?? '';
  const lines = [...document.querySelectorAll('.sidebar .table-row:not(.heading)')];
  const isGroupHeading = (line: Element) => line.classList.contains('group-heading');
  const rows = lines.filter((line) => !isGroupHeading(line)).map((row) => row.textContent);
  // The group headings standing above the list's first row, which the keys pass on their way up from it.
  const headingsAbove = Math.max(
    lines.findIndex((line) => !isGroupHeading(line)),
    0,
  );
  const filter = boxOf(document.querySelector(`.sidebar .${FILTER}`));
  const filterRow = boxOf(document.querySelector('.sidebar .filter-row'));
  // The scroll mark's track and block where the mark shows, none where it is not drawn.
  const shownBox = (element: Element | null) => (element?.getClientRects().length ? boxOf(element) : null);
  const track = shownBox(document.querySelector(`.sidebar .${SCROLL_MARK}`));
  const block = shownBox(document.querySelector(`.sidebar .${SCROLL_BLOCK}`));
  // How far right the rows' pictures reach, none where no row shows one.
  const icons = [...document.querySelectorAll('.sidebar .row-icon .icon')].map((icon) => icon.getBoundingClientRect());
  const iconsRight = icons.length > 0 ? Math.max(...icons.map((icon) => icon.right)) : null;
  // How far the page's glass ends below the sidebar's glass.
  const [pageGlass, sidebarGlass] = [
    document.querySelector(`.${GLASS_STACK}`),
    document.querySelector('.sidebar-glass'),
  ];
  const glassGap =
    pageGlass && sidebarGlass
      ? pageGlass.getBoundingClientRect().bottom - sidebarGlass.getBoundingClientRect().bottom
      : null;
  return {
    heading,
    rows,
    headings_above: headingsAbove,
    filter,
    filter_row: filterRow,
    track,
    block,
    icons_right: iconsRight,
    glass_gap: glassGap,
  };
}

/** Every name on the glass: its text, what it carries for the mouse-over, and whether it is cut. */
export function names(): object[] {
  const shown = [...(shownGlass()?.querySelectorAll<HTMLElement>('.name') ?? [])];
  return shown.map((name) => ({
    text: name.textContent,
    title: name.title,
    is_cut: name.scrollWidth > name.clientWidth,
    ends_in_cut: getComputedStyle(name).textOverflow === CUT,
  }));
}

/** Each of Arrange's cells that show a "+", which add a track or a scene: how far its "+" stands from its cell's
 * middle, across and down, in pixels. */
export function pluses(): object[] {
  const cells = [...(shownGlass()?.querySelectorAll<HTMLElement>('.add[data-target]') ?? [])];
  return cells
    .filter((cell) => cell.textContent !== '')
    .map((cell) => {
      const text = document.createRange();
      text.selectNodeContents(cell);
      const [[plusX, plusY], [boxX, boxY]] = [
        middleOf(text.getBoundingClientRect()),
        middleOf(cell.getBoundingClientRect()),
      ];
      return { cell: cell.className, across: plusX - boxX, down: plusY - boxY };
    });
}

/** The places of Arrange's grid a drop can land on. */
const ARRANGE_PLACES = '.arrange-grid > [data-target]';

/** How far either side of the middle between two places, in pixels, a point is as near the one as the other: the width
 * of the line that parts the drum tracks from the others, which stands there. */
const EVEN_ROOM = 2;

/** Where a place's box, inside the room its border gives it, starts and ends across, to the part of a pixel. */
function acrossInsideBorder(element: HTMLElement): [number, number] {
  const [box, style] = [element.getBoundingClientRect(), getComputedStyle(element)];
  return [box.left + Number.parseFloat(style.borderLeftWidth), box.right - Number.parseFloat(style.borderRightWidth)];
}

/** Whether a place stands uncovered on the glass: its middle shows the place itself or a part of it, such as a half of a
 * track's header, not a place over it. */
function isUncovered(place: HTMLElement): boolean {
  const shown = targetElement(document.elementFromPoint(...middle(place)));
  return shown !== null && place.contains(shown);
}

/** Each pair of places of Arrange's grid side by side in one row, both uncovered, in order across. */
function neighbours(): [HTMLElement, HTMLElement][] {
  const places = [...(shownGlass()?.querySelectorAll<HTMLElement>(ARRANGE_PLACES) ?? [])].filter(isUncovered);
  return pairs(places).filter(([left, right]) => {
    const [one, other] = [left.getBoundingClientRect(), right.getBoundingClientRect()];
    return one.top === other.top && one.right <= other.left;
  });
}

/** Each point across the room between two places side by side on Arrange's grid where a drop would land on other than
 * the nearer of the two or a part of it, such as a half of a track's header, measured along the row's middle: the two places' targets and the point's distance from the
 * first's box. */
export function gaps(): object[] {
  return neighbours().flatMap(([left, right]) => {
    const [[, from], [to]] = [acrossInsideBorder(left), acrossInsideBorder(right)];
    const [, down] = middle(left);
    const misses = [];
    for (let across = Math.ceil(from); across < to; across += 1) {
      const nearer = across - from < to - across ? left : right;
      const isEven = Math.abs(across - (from + to) * HALF) <= EVEN_ROOM;
      const landing = targetElement(document.elementFromPoint(across, down));
      if (!isEven && !(landing && nearer.contains(landing))) {
        misses.push({ from: left.dataset.target, to: right.dataset.target, at: across - from });
      }
    }
    return misses;
  });
}

/** The button or icon a person would point at by what it says under the pointer. */
export function titled(hint: string): HTMLElement | undefined {
  const clickable = [...document.querySelectorAll<HTMLElement>('[data-action], [data-target][title]')];
  return clickable.find((element) => element.title === hint);
}

type SubwindowShown = {
  title: string;
  rows: string[];
  is_in_place: boolean;
  width: number;
  height: number;
  cut: string[];
};

/** The subwindow that takes the keys: the dropdown open, which may be over a dialog, or else the dialog. */
function subwindowUnderKeys(): HTMLElement | null {
  return document.querySelector<HTMLElement>(`.${DROPDOWN}`) ?? document.querySelector<HTMLElement>(`.${SUBWINDOW}`);
}

/** The subwindow over the page, a dialog or a dropdown: its title (a dropdown's is the words of the thing it opened
 * from), its shown rows' words, its size, what of it shows cut (layout rule 16), and whether it stands where it
 * belongs: a dropdown just below or just above the thing it opened from, less than that thing's height away, lined up
 * with it, and at least as wide; a dialog boxed inside the page's glass. None where no subwindow is open. */
export function subwindow(): SubwindowShown | null {
  const frame = subwindowUnderKeys();
  if (!frame) {
    return null;
  }
  const shownRows = [...frame.querySelectorAll('.table-row')].filter((row) => !row.closest(`.${UNSEEN_TAB}`));
  const rows = shownRows.map((row) => row.textContent);
  const box = frame.getBoundingClientRect();
  const shown = { rows, width: box.width, height: box.height, cut: dialogTabsWhole() };
  const anchor = frame.dataset.anchor ? anchorOf(frame.dataset.anchor) : null;
  if (!frame.dataset.anchor || !anchor) {
    const stack = document.querySelector(`.${GLASS_STACK}`)?.getBoundingClientRect();
    const isBoxed = !frame.dataset.anchor && !!stack && isInside(box, stack) && !!frame.closest(`.${SHADE}`);
    return { title: frame.querySelector('.subwindow-title')?.textContent ?? '', is_in_place: isBoxed, ...shown };
  }
  const under = anchorBox(anchor);
  const isWithin = (gap: number) => gap >= 0 && gap < under.height;
  const isNext = isWithin(box.top - under.bottom) || isWithin(under.top - box.bottom);
  const isAsWide = box.width > under.width - EDGE_GRAIN;
  const title = words(anchor) ?? anchor.textContent;
  return { title, is_in_place: isNext && isAsWide && isLinedUp(box, anchor), ...shown };
}

/** Whether two edges are at one place. */
const isSameEdge = (one: number, other: number) => Math.abs(one - other) < EDGE_GRAIN;

/** Whether a dropdown is lined up with the thing it opened from: its left edge on that thing's, or left of it with its
 * right edge on the glass's where it would not fit; one of a block's types with its right edge on the block's, or past
 * it with its left edge on the glass's where it would not fit. */
function isLinedUp(box: DOMRect, anchor: Element): boolean {
  const block = blockOf(anchor)?.getBoundingClientRect();
  if (block) {
    return isSameEdge(box.right, block.right) || (box.right > block.right && isSameEdge(box.left, leftEdgeOf(anchor)));
  }
  const { left } = anchorBox(anchor);
  return isSameEdge(box.left, left) || (box.left < left && isSameEdge(box.right, rightEdgeOf(anchor)));
}

/** The middle of a box, where a pointer is aimed at it. */
export function middleOf(box: Box): [number, number] {
  return [box.left + box.width * HALF, box.top + box.height * HALF];
}

/** The middle of an element's box. */
export function middle(element: Element): [number, number] {
  return middleOf(element.getBoundingClientRect());
}

/** The page's text on the glass, less its legend, whose keys follow the cursor as it goes onto a field. */
export function pageText(glass: HTMLElement): string {
  const copy = glass.cloneNode(true);
  if (copy instanceof HTMLElement) {
    copy.querySelector(PAGE_LEGEND)?.remove();
  }
  return copy.textContent ?? '';
}

/** The legend at the foot of the page's glass. */
const PAGE_LEGEND = '.page-legend';

/** The action of the top bar's button under the keys' cursor; none while the keys are elsewhere. */
export function topBarCursor(): string | null {
  return document.querySelector<HTMLElement>(`.${TOP_BAR} .${CURSOR}`)?.dataset.action ?? null;
}

/** The titles of the glass's tabs, in their row's order. */
function tabTitles(): string[] {
  return [...(shownGlass()?.querySelectorAll(TAB) ?? [])].map(titleOf);
}

/** The names of the tabs of the part whose settings the panel shows; none for a part of one tab. */
function partTabTitles(): string[] {
  return [...(shownGlass()?.querySelectorAll(`.${PANEL_HEAD} > .${TAB_ROW} .tab`) ?? [])].map(titleOf);
}

/** Every thing the window shows under the keys' cursor where the keys are: in the subwindow open, which alone takes
 * them, what it opened from still showing its own; else anywhere a person sees it (on the glass shown, not one covered by it,
 * and off the glass), by its words or its classes. */
function cursors(): string[] {
  const glass = shownGlass();
  const isSeen = (element: Element) => [null, glass].includes(element.closest<HTMLElement>('.glass'));
  const keys = subwindowUnderKeys() ?? document;
  return [...keys.querySelectorAll(`.${CURSOR}`)].filter(isSeen).map((element) => words(element) ?? element.className);
}

/** The thing holding the web engine's focus, by its classes, where it is anything but the page itself or a text box
 * the person is typing into: the sidebar's filter box while Rust has the keys in it, or the box of a dialog open; none
 * where nothing else does. A box left holding the focus would take the arrows from llamatron. */
export function focused(): string | null {
  const element = document.activeElement;
  if (!element || element === document.body) {
    return null;
  }
  const isFilterTyped =
    element.classList.contains(FILTER) && document.querySelector('.sidebar')?.getAttribute('data-keys-in') === 'Filter';
  const isDialogBox = element.classList.contains('dialog-box') && element.closest(`.${SUBWINDOW}`) !== null;
  if (isFilterTyped || isDialogBox) {
    return null;
  }
  return element.className || element.tagName;
}

/** Everything one stop of a walk through the window reads at once: the regions' boxes, the layout rules broken and
 * those that looked at nothing, the top bar, the tabs drawn without an icon, the buttons silent under the pointer, how the page area is
 * covered, what the glass shows, the titles of its tabs and of the tabs of the part its panel shows, what shows the
 * keys' cursor, and what holds the web engine's focus. */
export function stop(): object {
  return {
    cursors: cursors(),
    focused: focused(),
    regions: regions(),
    layout: brokenRules(),
    idle_rules: idleRules(),
    top_bar: topBar(),
    tabs_without_icon: tabsWithoutIcon(),
    untitled: untitled(),
    covering: covering(),
    shown: shown(),
    tabs: tabTitles(),
    part_tabs: partTabTitles(),
  };
}

/** The headings of the glass's sections, in order. */
export function sectionHeadings(): string[] {
  return [...(shownGlass()?.querySelectorAll(`.sections .${SECTION_HEADING_CLASS} .cell`) ?? [])].map(
    (row) => row.textContent,
  );
}
