// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
// A dialog's box to type into: its text is Rust's, every change is sent as the sidebar's filter's is, and it takes no
// character, typed or pasted, past the most its value declares. An answer to an earlier character leaves the box as it
// is while a later one is on its way, so that no character of a name typed fast is lost.
import { useLayoutEffect, useRef } from 'preact/hooks';
import { hasLaterText } from '../bridge';
import { KEYS_BOX } from '../classNames';
import type { UiTextBox } from '../generated/descriptions';

/** A dialog's box. */
const DIALOG_BOX = 'dialog-box';
/** A dialog's box on its drawing's last line. */
const ON_LAST_LINE = 'on-last-line';

/** The element of a box, Rust's text put in it as Rust gives it. */
function useBox<Box extends HTMLInputElement | HTMLTextAreaElement>(text: string) {
  const drawn = useRef<Box>(null);
  useLayoutEffect(() => {
    if (drawn.current && drawn.current.value !== text && !hasLaterText()) {
      drawn.current.value = text;
    }
  });
  return drawn;
}

/** The same, the caret given to it as the dialog opens. */
function useOpenedBox<Box extends HTMLInputElement | HTMLTextAreaElement>(text: string) {
  const drawn = useBox<Box>(text);
  useLayoutEffect(() => {
    drawn.current?.focus();
  }, []);
  return drawn;
}

/** An area of several lines, of its own size, such as the set's description. */
function AreaBox({ box, area }: { box: UiTextBox; area: NonNullable<UiTextBox['area']> }) {
  return (
    <textarea
      class={`${DIALOG_BOX} area`}
      spellcheck={false}
      data-target={box.target}
      maxLength={box.longest}
      ref={useOpenedBox<HTMLTextAreaElement>(box.text)}
      style={{ '--area-rows': area.rows, '--area-columns': area.columns }}
    />
  );
}

/** A box of one line, such as a new folder's name. One on its drawing's last line is over that line, which the drawing
 * leaves blank, so that the size of the dialog does not change. */
function LineBox({ box }: { box: UiTextBox }) {
  return (
    <input
      class={box.is_on_last_line ? `${DIALOG_BOX} ${ON_LAST_LINE}` : DIALOG_BOX}
      type="text"
      spellcheck={false}
      data-target={box.target}
      maxLength={box.longest}
      ref={useOpenedBox<HTMLInputElement>(box.text)}
    />
  );
}

/** A dialog's box, which has the caret as the dialog opens. */
export function DialogBox({ box }: { box: UiTextBox }) {
  return box.area ? <AreaBox box={box} area={box.area} /> : <LineBox box={box} />;
}

/** A box that has the caret while Rust says that the keys are in it, such as the one a file's name is typed in: the text
 * offered as it opens is selected, so that what is typed replaces it. */
export function KeysBox({ box, hasKeys, placeholder }: { box: UiTextBox; hasKeys: boolean; placeholder?: string }) {
  const drawn = useBox<HTMLInputElement>(box.text);
  useLayoutEffect(() => {
    drawn.current?.select();
  }, []);
  useLayoutEffect(() => {
    if (hasKeys) {
      drawn.current?.focus();
    } else {
      drawn.current?.blur();
    }
  });
  return (
    <input
      class={`${DIALOG_BOX} ${KEYS_BOX}`}
      type="text"
      placeholder={placeholder}
      spellcheck={false}
      data-target={box.target}
      maxLength={box.longest}
      ref={drawn}
    />
  );
}
