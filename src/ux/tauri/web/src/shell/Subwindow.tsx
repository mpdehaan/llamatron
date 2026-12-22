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
// at a time.
import { useLayoutEffect } from 'preact/hooks';
import { DROPDOWN, LEAVING, SONG_BUTTON, SUBWINDOW, TOP_BAR } from '../classNames';
import {
  type UiDropdownAnchor,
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
import { ScrollMark } from '../widgets/ScrollBox';
import { AREA_END, SCROLL_AREA, SCROLL_FRAME, useCursorInView, useOverflowMark } from '../widgets/scrolling';

/** The glass around a dialog, a click on which closes the dialog as ESC does. */
export const SHADE = 'subwindow-shade';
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
/** A subwindow open as a dialog. */
type UiOpenDialog = Extract<UiSubwindowDescription, { state: typeof UiSubwindowDescriptionStates.Open }>;

export function Subwindow({ subwindow }: { subwindow: UiSubwindowDescription | null }) {
  if (subwindow?.state !== UiSubwindowDescriptionStates.Open) {
    return null;
  }
  return (
    <div class={SHADE} data-closing-action={subwindow.close ?? undefined}>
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
  const frame = useOverflowMark(AREA_END.Anywhere);
  return (
    <div class={`${SCROLL_FRAME} dialog-frame`} ref={frame}>
      <div class={`glass tab-looks ${SCROLL_AREA}`}>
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
      </div>
      <ScrollMark />
    </div>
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
 * outline of a drawing's cursor among the drawing's shapes, or one of the top bar's buttons by its action. */
function anchorSelector(anchor: UiDropdownAnchor): string {
  if ('Target' in anchor) {
    return `[data-target="${anchor.Target}"]`;
  }
  if ('DrawingCursor' in anchor) {
    return `[data-target="${anchor.DrawingCursor}"] .${SHAPES_CLASS} .${roleClass(RoleValues.Cursor)}`;
  }
  return `.${TOP_BAR} [data-action="${anchor.TopBarButton}"]`;
}

/** The thing a dropdown opened from, by where the page finds it: the last drawn so, as the page shown stands over
 * Arrange's glass, whose targets the page's may repeat; none on a glass leaving. A part of the top bar's song button
 * stands for the whole button, whose width the dropdown takes. */
export function anchorOf(selector: string): Element | null {
  const drawn = [...document.querySelectorAll(selector)].filter((each) => !each.closest(`.${LEAVING}`));
  const last = drawn.at(-1);
  return last?.closest(`.${SONG_BUTTON}`) ?? last ?? null;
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

/** The anchor's box handed to the style sheet, which places the dropdown from it; the dropdown goes above where the
 * room below cannot hold it and the room above is larger. */
function placeDropdown(dropdown: HTMLElement, anchor: Element): void {
  const box = anchorBox(anchor);
  const below = window.innerHeight - box.bottom;
  const area = dropdown.querySelector<HTMLElement>(`:scope > .${SCROLL_AREA}`);
  // The dropdown's height with every row shown: what its area holds, beside the dropdown's own edges.
  const wanted = area ? area.scrollHeight + dropdown.offsetHeight - area.clientHeight : dropdown.scrollHeight;
  const isAbove = wanted > below && box.top > below;
  dropdown.dataset.side = isAbove ? 'above' : 'below';
  const at = { left: box.left, top: box.top, bottom: box.bottom, width: box.width, room: isAbove ? box.top : below };
  for (const [name, pixels] of Object.entries(at)) {
    dropdown.style.setProperty(`--anchor-${name}`, `${pixels}px`);
  }
}

export function Dropdown({ subwindow }: { subwindow: UiSubwindowDescription | null }) {
  const frame = useOverflowMark();
  const open = subwindow?.state === UiSubwindowDescriptionStates.Dropdown ? subwindow : null;
  const anchor = open && anchorSelector(open.anchor);
  useLayoutEffect(() => {
    const found = anchor === null ? null : anchorOf(anchor);
    if (frame.current && found) {
      placeDropdown(frame.current, found);
    }
  });
  // The cursor's row brought into view as the keys move it past the rows shown or a letter typed moves its row; the pointer scrolls it freely between.
  const area = useCursorInView(open?.list.cursor ?? null, open?.search?.text);
  if (!open) {
    return null;
  }
  const kind = 'TopBarButton' in open.anchor ? `${DROPDOWN} top-bar-dropdown` : DROPDOWN;
  return (
    <div
      class={`${kind} ${SCROLL_FRAME}`}
      ref={frame}
      data-anchor={anchor}
      data-leaving-closes={open.leaving_closes ?? undefined}
    >
      <div class={SCROLL_AREA} ref={area}>
        <SearchLine line={open.search} />
        <List list={open.list} />
        <HiddenRows line={open.search} />
      </div>
      <ScrollMark />
    </div>
  );
}
