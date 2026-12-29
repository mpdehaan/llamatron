// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
// A subwindow: a dialog drawn on the page's glass, centered over it, as a text screen draws a box, so that the window
// stays one piece of hardware: its title above its tabs, where it has them (Help's), and one of the looks and its
// buttons, such as OK and Cancel, under it, closed by ESC or by those buttons, and by the button in its upper right
// corner where it has one (Help's X);
// or a dropdown, a box on the glass touching the thing it opened from, just below it, or above it where there is more room there, the page under it left
// as it was, marked with the action that closes it once the pointer leaves both where Rust says leaving closes it. A
// dialog's tabs not shown are drawn unseen under the one shown, so that the dialog keeps its largest tab's size. One
// at a time, but for the dropdown of a dialog's field, which is over its dialog.
import { DROPDOWN, GLASS_STACK, LEAVING, SONG_BUTTON, SUBWINDOW, TOP_BAR } from '../classNames';
import {
  type UiDropdownAnchor,
  UiDropdownAnchorKinds,
  type UiDropdownFoot,
  type UiSearchLine,
  type UiSubwindowDescription,
  UiSubwindowDescriptionStates,
  type UiSubwindowStyle,
  UiSubwindowStyleValues,
  type UiTextBox,
  RoleValues,
} from '../generated/descriptions';
import { Look } from '../looks/Look';
import { List } from '../looks/List';
import { ButtonBar } from '../widgets/ButtonBar';
import { SHAPES_CLASS, roleClass } from '../widgets/Drawing';
import { GlassTabs } from '../widgets/GlassTabs';
import { TILE_CELL, TILE_TYPE } from '../widgets/PartTiles';
import { ScrollFrame } from '../widgets/ScrollFrame';
import { AREA_END, SCROLL_AREA } from '../widgets/scrolling';

/** The glass around a dialog, a click on which closes the dialog as ESC does. */
export const SHADE = 'subwindow-shade';
/** The same while a dropdown is open from a field of the dialog: a click on the dialog closes the dropdown alone. */
const UNDER_DROPDOWN = 'under-dropdown';
/** The upper right corner of a dialog's title line, where the button that closes it stands, its icon alone (Help's X). */
const CLOSE_CORNER = 'close-corner';
/** A tab's look drawn unseen under the one shown, holding the dialog to its largest tab's size. */
export const UNSEEN_TAB = 'unseen-tab';
/** A dialog's box standing on its drawing's last line. */
const ON_LAST_LINE = 'on-last-line';
/** The line over a picker's list its search is typed on. */
export const SEARCH_LINE = 'search-line';
/** A dialog's class for the style of its margins: every dialog's plain ones, or Help's wide ones. */
const STYLE_CLASSES: Record<UiSubwindowStyle, string> = {
  [UiSubwindowStyleValues.Plain]: SUBWINDOW,
  [UiSubwindowStyleValues.Wide]: `${SUBWINDOW} wide`,
};
/** A subwindow open as a dialog, and one open as a dropdown. */
type UiOpenDialog = Extract<UiSubwindowDescription, { state: typeof UiSubwindowDescriptionStates.Open }>;
type UiOpenDropdown = Extract<UiSubwindowDescription, { state: typeof UiSubwindowDescriptionStates.Dropdown }>;

export function Subwindow({ subwindow }: { subwindow: UiSubwindowDescription | null }) {
  if (subwindow?.state !== UiSubwindowDescriptionStates.Open) {
    return null;
  }
  return (
    <div
      class={subwindow.dropdown ? `${SHADE} ${UNDER_DROPDOWN}` : SHADE}
      data-closing-action={subwindow.close ?? undefined}
    >
      <div class={STYLE_CLASSES[subwindow.style]}>
        <div class="subwindow-head">
          <div class="subwindow-title">{subwindow.title}</div>
          {subwindow.close_button && (
            <span class={CLOSE_CORNER}>
              <ButtonBar buttons={[subwindow.close_button]} />
            </span>
          )}
        </div>
        {subwindow.tabs.labels.length > 0 && <GlassTabs tabs={subwindow.tabs} cursor={null} />}
        <TabLooks subwindow={subwindow} />
        {subwindow.text_box && !subwindow.text_box.is_on_last_line && <DialogBox box={subwindow.text_box} />}
        {subwindow.buttons.length > 0 && <ButtonBar buttons={subwindow.buttons} cursor={subwindow.button_cursor} />}
      </div>
    </div>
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

/** The caret given to a dialog's box as the dialog opens. */
function giveCaret(box: HTMLElement | null): void {
  box?.focus();
}

/** A dialog's box to type into, such as Save As's file name, or an area of several lines of its own size, such as the
 * set's description: it has the caret while the dialog is open, its text Rust's, every change sent as the sidebar's
 * filter's is, and it takes no character, typed or pasted, past the most its value declares. A box on its drawing's
 * last line stands over that line, which the drawing leaves blank, so that the dialog keeps its size. */
function DialogBox({ box }: { box: UiTextBox }) {
  if (box.area) {
    const size = { '--area-rows': box.area.rows, '--area-columns': box.area.columns };
    return (
      <textarea
        class="dialog-box area"
        spellcheck={false}
        data-target={box.target}
        value={box.text}
        maxLength={box.longest}
        ref={giveCaret}
        style={size}
      />
    );
  }
  return (
    <input
      class={box.is_on_last_line ? `dialog-box ${ON_LAST_LINE}` : 'dialog-box'}
      type="text"
      spellcheck={false}
      data-target={box.target}
      value={box.text}
      maxLength={box.longest}
      ref={giveCaret}
    />
  );
}

/** Where the page finds the thing a dropdown opened from: one of the page's or the sidebar's by its target, the
 * outline of a drawing's cursor among the drawing's shapes, or the song's button, whose width the dropdown takes. */
function anchorSelector(anchor: UiDropdownAnchor): string {
  switch (anchor.kind) {
    case UiDropdownAnchorKinds.Target:
      return `[data-target="${anchor.target}"]`;
    case UiDropdownAnchorKinds.DrawingCursor:
      return `[data-target="${anchor.target}"] .${SHAPES_CLASS} .${roleClass(RoleValues.Cursor)}`;
    case UiDropdownAnchorKinds.SongButton:
      return `.${SONG_BUTTON}`;
  }
}

/** The thing a dropdown opened from, by where the page finds it: the last drawn so, as the page shown stands over
 * Arrange's glass, whose targets the page's may repeat; none on a glass leaving. */
export function anchorOf(selector: string): Element | null {
  const drawn = [...document.querySelectorAll(selector)].filter((each) => !each.closest(`.${LEAVING}`));
  return drawn.at(-1) ?? null;
}

/** Whether an element is drawn, not left off the top bar as the window narrowed (leaving.ts). */
function isDrawn(element: Element): boolean {
  return element.getClientRects().length > 0;
}

/** The nearest thing drawn before an element on the top bar, at its own level or the levels round it. */
function drawnBefore(element: Element): Element | null {
  for (let at: Element | null = element; at && !at.classList.contains(TOP_BAR); at = at.parentElement) {
    for (let before = at.previousElementSibling; before; before = before.previousElementSibling) {
      if (isDrawn(before)) {
        return before;
      }
    }
  }
  return null;
}

/** Where the thing a dropdown opened from stands: its own box, or, for a button left off the top bar, the place it
 * would take, a gap after the nearest thing drawn before it, such as the set's file name. */
export function anchorBox(anchor: Element): DOMRect {
  const before = isDrawn(anchor) ? null : drawnBefore(anchor);
  if (!before) {
    return anchor.getBoundingClientRect();
  }
  const bar = anchor.closest(`.${TOP_BAR}`);
  const gap = bar ? Number.parseFloat(getComputedStyle(bar).columnGap) : 0;
  const box = before.getBoundingClientRect();
  return new DOMRect(box.right + gap, box.top, 0, box.height);
}

/** The edge a dropdown stops at on its right: that of the glass its anchor stands on, or the window's for an anchor off
 * the page's glass. */
export function rightEdgeOf(anchor: Element): number {
  return anchor.closest(`.${GLASS_STACK}`)?.getBoundingClientRect().right ?? window.innerWidth;
}

/** The left edge of the glass its anchor is on, or the window's for an anchor off the page's glass. */
export function leftEdgeOf(anchor: Element): number {
  return anchor.closest(`.${GLASS_STACK}`)?.getBoundingClientRect().left ?? 0;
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
  const { left } = anchorBox(anchor);
  const glassRight = rightEdgeOf(anchor);
  return left + width > glassRight ? { end: 'right', at: glassRight } : { end: 'left', at: left };
}

/** The anchor's box handed to the style sheet, which places the dropdown from it: across the window as `edgeFor` says,
 * and below the anchor, or above it where the room below cannot contain it and the room above is larger. */
function placeDropdown(dropdown: HTMLElement, anchor: Element): void {
  const box = anchorBox(anchor);
  const below = window.innerHeight - box.bottom;
  const area = dropdown.querySelector<HTMLElement>(`:scope > .${SCROLL_AREA}`);
  // The dropdown's height with every row shown: what its area holds, beside the dropdown's own edges.
  const wanted = area ? area.scrollHeight + dropdown.offsetHeight - area.clientHeight : dropdown.scrollHeight;
  const isAbove = wanted > below && box.top > below;
  dropdown.dataset.side = isAbove ? 'above' : 'below';
  const at = {
    top: box.top,
    bottom: box.bottom,
    width: box.width,
    room: isAbove ? box.top : below,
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

export function Dropdown({ subwindow }: { subwindow: UiSubwindowDescription | null }) {
  const dropdown = dropdownOf(subwindow);
  if (!dropdown) {
    return null;
  }
  const { search, list, title, foot, leaving_closes } = dropdown;
  const anchor = anchorSelector(dropdown.anchor);
  const place = (frame: HTMLElement) => {
    const found = anchorOf(anchor);
    if (found) {
      placeDropdown(frame, found);
    }
  };
  const isSongs = dropdown.anchor.kind === UiDropdownAnchorKinds.SongButton;
  return (
    <ScrollFrame
      frame={{
        class: isSongs ? `${DROPDOWN} top-bar-dropdown` : DROPDOWN,
        'data-anchor': anchor,
        'data-leaving-closes': leaving_closes ?? undefined,
      }}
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
