// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
// A subwindow: a dialog drawn on the glass, centered on the page, as a text screen draws a box, so that the window
// stays one piece of hardware: its title above its tabs, where it has them (Help's), and one of the looks and its
// buttons, such as OK and Cancel, under it, closed by ESC or by those buttons, and by the X in its upper right corner
// where it has one; a window of settings is a dialog with that X alone, whose name is in its title bar;
// or a dropdown, a box on the glass touching the thing it opened from, just below it, or above it where its first lines
// do not fit below and there is more room above, the page under it left as it was. A dialog's tabs not shown are drawn
// unseen under the one shown, so that the dialog's size is its largest tab's. One at a time, but for the dropdown of a
// dialog's field, which is over its dialog, and a question that a dialog asks, which is over that one.
import { DROPDOWN, GLASS_STACK, SUBWINDOW, WINDOW_GLASS } from '../classNames';
import {
  type ClipPicture,
  type GlassColor,
  type UiDragDescription,
  type UiDropdownAnchor,
  UiDropdownAnchorKinds,
  type UiDropdownFoot,
  type UiLegendDescription,
  UiPageDescriptionLooks,
  type UiSearchLine,
  type UiSubwindowDescription,
  UiSubwindowDescriptionStates,
  type UiSubwindowStyle,
  UiSubwindowStyleValues,
  RoleValues,
} from '../generated/descriptions';
import { ICON_DRAWINGS, Icon } from '../icons';
import { Look } from '../looks/Look';
import { List } from '../looks/List';
import { ButtonBar } from '../widgets/ButtonBar';
import { SHAPES_CLASS, roleClass } from '../widgets/Drawing';
import { GlassTabs } from '../widgets/GlassTabs';
import { TILE_CELL, TILE_TYPE } from '../widgets/PartTiles';
import { ScrollFrame } from '../widgets/ScrollFrame';
import { AREA_END, SCROLL_AREA, lineOf } from '../widgets/scrolling';
import { DialogBox } from './DialogBox';
import { FolderPart, QuestionPart } from './FilesPart';
import { LegendUnderDialog } from './Legend';
import { PatternsPart } from './PatternsPart';
import { colorOver, frontColor } from './glassColor';

/** The glass around a dialog, a click on which closes the dialog as ESC does. */
export const SHADE = 'subwindow-shade';
/** The same while a dropdown is open from a field of the dialog: a click on the dialog closes the dropdown alone. */
const UNDER_DROPDOWN = 'under-dropdown';
/** The same around a dialog that nothing else is drawn on the window's glass with. */
const ALONE = 'alone';
/** The upper right corner of a dialog's title line, where the X that closes it is, its icon alone. */
const CLOSE_CORNER = 'close-corner';
/** A dialog whose title is in a dark bar that reaches its edges. */
const TITLE_BAR = 'with-title-bar';
/** A window of settings, which a press outside it closes. */
export const SETTINGS_WINDOW = 'settings-window';
/** The window of settings that shows the set's patterns. */
const PATTERNS_WINDOW = 'patterns-window';
/** A tab's look drawn unseen under the one shown, holding the dialog to its largest tab's size. */
export const UNSEEN_TAB = 'unseen-tab';
/** The line over a picker's list its search is typed on. */
export const SEARCH_LINE = 'search-line';
/** A dialog's class for its style: with plain margins, with Help's wide ones, a window of settings, one that asks for a
 * file, or a question about a file. */
const STYLE_CLASSES: Record<UiSubwindowStyle, string> = {
  [UiSubwindowStyleValues.Plain]: SUBWINDOW,
  [UiSubwindowStyleValues.Wide]: `${SUBWINDOW} wide`,
  [UiSubwindowStyleValues.Settings]: `${SUBWINDOW} ${TITLE_BAR} ${SETTINGS_WINDOW}`,
  [UiSubwindowStyleValues.Folder]: `${SUBWINDOW} ${TITLE_BAR} folder-dialog`,
  [UiSubwindowStyleValues.Question]: `${SUBWINDOW} ${TITLE_BAR} question-dialog`,
};
/** A subwindow open as a dialog, and one open as a dropdown. */
type UiOpenDialog = Extract<UiSubwindowDescription, { state: typeof UiSubwindowDescriptionStates.Open }>;
type UiOpenDropdown = Extract<UiSubwindowDescription, { state: typeof UiSubwindowDescriptionStates.Dropdown }>;

/** What is open, and the color of the glass that it opened over. */
type UiSubwindowShown = { subwindow: UiSubwindowDescription | null; glassColor: GlassColor };

/** What the page gives a dialog over it: the legend at the page's foot, the pictures of the patterns, by their names,
 * and the drag under way. */
type UiGivenByPage = {
  legend: UiLegendDescription | null;
  pictures: Record<string, ClipPicture>;
  drag: UiDragDescription | null;
};

/** The dialog open, and the question asked over it where one is, each over the page's legend. */
export function Subwindow({ subwindow, glassColor, ...given }: UiSubwindowShown & UiGivenByPage) {
  if (subwindow?.state !== UiSubwindowDescriptionStates.Open) {
    return null;
  }
  const color = colorOver(glassColor);
  return (
    <>
      <Dialog dialog={subwindow} color={color} {...given} />
      <Subwindow subwindow={subwindow.question ?? null} glassColor={color} {...given} />
    </>
  );
}

/** A dialog on the glass around it. */
function Dialog({
  dialog,
  color,
  legend,
  pictures,
  drag,
}: { dialog: UiOpenDialog; color: GlassColor } & UiGivenByPage) {
  const shade = [SHADE, dialog.dropdown && UNDER_DROPDOWN, dialog.is_alone && ALONE].filter(Boolean).join(' ');
  const style = STYLE_CLASSES[dialog.style];
  return (
    <div class={shade} data-closing-action={dialog.close ?? undefined}>
      <div class={dialog.patterns ? `${style} ${PATTERNS_WINDOW}` : style} data-glass={color}>
        <div class="subwindow-head">
          {dialog.files?.icon && <Icon icon={ICON_DRAWINGS[dialog.files.icon]} />}
          <div class="subwindow-title">{dialog.title}</div>
          {dialog.close_button && (
            <span class={CLOSE_CORNER}>
              <ButtonBar buttons={[dialog.close_button]} />
            </span>
          )}
        </div>
        <Body dialog={dialog} pictures={pictures} drag={drag} />
        {dialog.buttons.length > 0 && <ButtonBar buttons={dialog.buttons} cursor={dialog.button_cursor} />}
      </div>
      <LegendUnderDialog legend={legend} />
    </div>
  );
}

/** What a dialog shows from its title to its buttons: its tabs, its look and its box, or what one about files or about
 * patterns does. */
function Body({ dialog, pictures, drag }: { dialog: UiOpenDialog } & Omit<UiGivenByPage, 'legend'>) {
  const { files, patterns, look, text_box: box, question } = dialog;
  const isUnderQuestion = question !== undefined;
  if (files?.folder) {
    return <FolderPart folder={files.folder} look={look} box={box} isUnderQuestion={isUnderQuestion} />;
  }
  if (patterns && box && look.look === UiPageDescriptionLooks.List) {
    const shown = { part: patterns, list: look, box, isUnderQuestion, pictures, drag };
    return <PatternsPart {...shown} />;
  }
  if (files) {
    return <QuestionPart line={files.line} box={box} />;
  }
  return (
    <>
      {dialog.tabs.labels.length > 0 && <GlassTabs tabs={dialog.tabs} cursor={null} />}
      <TabLooks subwindow={dialog} />
      {box && !box.is_on_last_line && <DialogBox box={box} />}
    </>
  );
}

/** A dialog's tabs' looks, the one shown over those drawn unseen. */
function TabLooks({ subwindow }: { subwindow: UiOpenDialog }) {
  // A dialog keeps its size whatever its box shows, so its text stops anywhere rather than on a whole line.
  return (
    <ScrollFrame
      frame={{ class: 'dialog-frame' }}
      area={{ class: 'glass tab-looks' }}
      cursor={subwindow.look.cursor}
      end={AREA_END.Anywhere}
    >
      <div class="tab-look">
        <SearchLine line={subwindow.search} />
        <Look page={subwindow.look} />
        <HiddenRows line={subwindow.search} />
      </div>
      {subwindow.unseen_tabs.map((page) => (
        <div class={`tab-look ${UNSEEN_TAB}`} aria-hidden="true">
          <SearchLine line={subwindow.search} />
          <Look page={page} />
        </div>
      ))}
      {subwindow.text_box?.is_on_last_line && <DialogBox box={subwindow.text_box} />}
    </ScrollFrame>
  );
}

/** The line over a picker's list its search is typed on, in place as the list scrolls under it, saying what it is for
 * while nothing is typed. */
function SearchLine({ line }: { line: UiSearchLine | null }) {
  if (line === null) {
    return null;
  }
  return (
    <div class={SEARCH_LINE}>{line.text === '' ? <span class="placeholder">{line.placeholder}</span> : line.text}</div>
  );
}

/** The room of the rows a picker's search hides, under those it finds, so that the list keeps its height. */
function HiddenRows({ line }: { line: UiSearchLine | null }) {
  return line && <div class="hidden-rows" style={{ '--hidden-rows': line.hidden_rows }} />;
}

/** What stands at a dropdown's foot, in place as its list scrolls over it: the text of the choice under the cursor. */
function Foot({ foot }: { foot: UiDropdownFoot | undefined }) {
  return (
    foot && (
      <div class="dropdown-foot" style={{ '--foot-cells': foot.widest_cells }}>
        {foot.text}
      </div>
    )
  );
}

/** Where the page finds the thing a dropdown opened from: one of the page's or the sidebar's by its target, or the
 * outline of a drawing's cursor among the drawing's shapes. */
function anchorSelector(anchor: UiDropdownAnchor): string {
  switch (anchor.kind) {
    case UiDropdownAnchorKinds.Target:
      return `[data-target="${anchor.target}"]`;
    case UiDropdownAnchorKinds.DrawingCursor:
      return `[data-target="${anchor.target}"] .${SHAPES_CLASS} .${roleClass(RoleValues.Cursor)}`;
  }
}

/** The thing a dropdown opened from, by where the page finds it: the last drawn so, as the page shown stands over
 * Arrange's glass, whose targets the page's may repeat. */
export function anchorOf(selector: string): Element | null {
  return [...document.querySelectorAll(selector)].at(-1) ?? null;
}

/** The part of the glass a dropdown's anchor is on: the page's, or the window's whole glass for one off the page. */
function glassOf(anchor: Element): DOMRect | undefined {
  return anchor.closest(`.${GLASS_STACK}, .${WINDOW_GLASS}`)?.getBoundingClientRect();
}

/** The edge a dropdown stops at on its right: that of the part of the glass its anchor is on. */
export function rightEdgeOf(anchor: Element): number {
  return glassOf(anchor)?.right ?? window.innerWidth;
}

/** The left edge of the part of the glass its anchor is on. */
export function leftEdgeOf(anchor: Element): number {
  return glassOf(anchor)?.left ?? 0;
}

/** The block whose type a dropdown changes: the tile, or the tab's own part of a shared tile, that the type it opened
 * from is on; none for a dropdown of any other thing. */
export function blockOf(anchor: Element): Element | null {
  return anchor.classList.contains(TILE_TYPE) ? anchor.closest(`.${TILE_CELL}`) : null;
}

/** Which edge of a dropdown is placed, and where across the window. */
type PlacedEdge = { end: 'left' | 'right'; at: number };

/** Where a dropdown of a width is across the window: its left edge on its anchor's, or its right edge on the glass's
 * where the room between the two is too narrow; one that changes a block's type has its right edge on the block's, or
 * its left edge on the glass's where that room is too narrow. */
function edgeFor(anchor: Element, width: number): PlacedEdge {
  const block = blockOf(anchor)?.getBoundingClientRect();
  if (block) {
    const glassLeft = leftEdgeOf(anchor);
    return block.right - width < glassLeft ? { end: 'left', at: glassLeft } : { end: 'right', at: block.right };
  }
  const { left } = anchor.getBoundingClientRect();
  const glassRight = rightEdgeOf(anchor);
  return left + width > glassRight ? { end: 'right', at: glassRight } : { end: 'left', at: left };
}

/** The fewest lines of a dropdown that open below its anchor, the rest scrolled to. */
const LEAST_LINES_BELOW = 6;

/** The least height that a dropdown opens in below its anchor: that of its first lines, or of all it contains. */
function leastHeightBelow(dropdown: HTMLElement): number {
  const area = dropdown.querySelector<HTMLElement>(`:scope > .${SCROLL_AREA}`);
  if (!area) {
    return dropdown.scrollHeight;
  }
  const edges = dropdown.offsetHeight - area.clientHeight;
  return Math.min(area.scrollHeight, LEAST_LINES_BELOW * lineOf(area)) + edges;
}

/** The anchor's box given to the style sheet, which places the dropdown from it: across the window as `edgeFor` says,
 * and below the anchor, or above it where the dropdown's first lines do not fit below and the room above is larger. It
 * ends at the edge of the window's glass. */
function placeDropdown(dropdown: HTMLElement, anchor: Element): void {
  const box = anchor.getBoundingClientRect();
  const glass = anchor.closest(`.${WINDOW_GLASS}`)?.getBoundingClientRect();
  const below = (glass?.bottom ?? window.innerHeight) - box.bottom;
  const above = box.top - (glass?.top ?? 0);
  const isAbove = leastHeightBelow(dropdown) > below && above > below;
  dropdown.dataset.side = isAbove ? 'above' : 'below';
  const at = {
    top: box.top,
    bottom: box.bottom,
    width: box.width,
    room: isAbove ? above : below,
    'glass-right': rightEdgeOf(anchor),
  };
  for (const [name, pixels] of Object.entries(at)) {
    dropdown.style.setProperty(`--anchor-${name}`, `${pixels}px`);
  }
  // After the limits of its width are given, which its own width follows.
  const edge = edgeFor(anchor, dropdown.offsetWidth);
  dropdown.dataset.end = edge.end;
  dropdown.style.setProperty('--dropdown-edge', `${edge.at}px`);
}

/** The dropdown a description has: itself, or the one open from a field of its dialog. */
function dropdownOf(subwindow: UiSubwindowDescription | null | undefined): UiOpenDropdown | null {
  if (subwindow?.state === UiSubwindowDescriptionStates.Open) {
    return dropdownOf(subwindow.dropdown);
  }
  return subwindow?.state === UiSubwindowDescriptionStates.Dropdown ? subwindow : null;
}

/** The dropdown open, in the color of what it opened from: the page, or a dialog. */
export function Dropdown({ subwindow, glassColor }: UiSubwindowShown) {
  const dropdown = dropdownOf(subwindow);
  if (!dropdown) {
    return null;
  }
  const { search, list, title, foot } = dropdown;
  const anchor = anchorSelector(dropdown.anchor);
  const place = (frame: HTMLElement) => {
    const found = anchorOf(anchor);
    if (found) {
      placeDropdown(frame, found);
    }
  };
  return (
    <ScrollFrame
      frame={{ class: DROPDOWN, 'data-anchor': anchor, 'data-glass': frontColor(subwindow, glassColor) }}
      cursor={list.cursor}
      search={search?.text}
      place={place}
    >
      {title !== undefined && <div class="dropdown-title">{title}</div>}
      <SearchLine line={search} />
      <List list={list} />
      <HiddenRows line={search} />
      <Foot foot={foot} />
    </ScrollFrame>
  );
}
