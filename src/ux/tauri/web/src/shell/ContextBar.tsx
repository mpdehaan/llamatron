// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
// The line over the page, the same height on every page: at its left the llama with its word, a button that shows
// Arrange, lit while Arrange is shown; then a place for each kind of thing that can belong to the page,
// always at the same spot, blank where the page has none; and at its right end the clock, which the lights' loop writes
// (lights.ts).
import { CONTEXT_BAR, CONTEXT_CELL, CONTEXT_PLACE, CLOCK_TIME, CLOCK_WHAT, CURSOR } from '../classNames';
import {
  KeyRegionValues,
  type UiBarButton,
  type UiContextBarDescription,
  type UiContextCell,
} from '../generated/descriptions';
import { ICON_DRAWINGS, Icon } from '../icons';
import { CutText } from '../widgets/CutText';

/** A thing's classes: whether its page is the page shown, and whether the keys' cursor is on it. */
function cellClass(own: string, isShown: boolean, isUnderCursor: boolean): string {
  return [own, isShown && 'shown', isUnderCursor && CURSOR].filter(Boolean).join(' ');
}

type LlamaButton = { button: UiBarButton; word: string; isOnArrange: boolean; isUnderCursor: boolean };

/** The llama's button, the llama and its word, lit while Arrange is shown. */
function Llama({ button, word, isOnArrange, isUnderCursor }: LlamaButton) {
  return (
    <span class={cellClass('llama', isOnArrange, isUnderCursor)} data-action={button.action} title={button.hint}>
      {button.icon && <Icon icon={ICON_DRAWINGS[button.icon]} />}
      {word}
    </span>
  );
}

/** A thing in its place: its icon as tall as both of its lines, the word of its kind, and its name under it, cut at its
 * right with "…", the whole name under the pointer. */
function Cell({ cell, isUnderCursor }: { cell: UiContextCell; isUnderCursor: boolean }) {
  return (
    <span class={cellClass(CONTEXT_CELL, cell.is_shown, isUnderCursor)} data-target={cell.target}>
      <Icon icon={ICON_DRAWINGS[cell.icon]} />
      <span class="context-words">
        <span class="context-kind">{cell.kind}</span>
        <CutText text={cell.name} />
      </span>
    </span>
  );
}

/** The places of the line, one for each kind in the order given, the cursor counted over the llama and the filled ones. */
function Places({ places, cursor }: Pick<UiContextBarDescription, 'places' | 'cursor'>) {
  const filled = places.filter((cell) => cell !== null);
  return places.map((cell, place) => (
    <span class={CONTEXT_PLACE} key={place}>
      {cell && <Cell cell={cell} isUnderCursor={cursor === filled.indexOf(cell) + 1} />}
    </span>
  ));
}

export function ContextBar({ bar }: { bar: UiContextBarDescription | null }) {
  return (
    <nav class={CONTEXT_BAR} data-keys={KeyRegionValues.ContextBar}>
      {bar?.llama && (
        <Llama
          button={bar.llama}
          word={bar.llama_word}
          isOnArrange={bar.is_on_arrange}
          isUnderCursor={bar.cursor === 0}
        />
      )}
      {bar && <Places places={bar.places} cursor={bar.cursor} />}
      <span class="clock">
        <span class={CLOCK_TIME} />
        <span class={CLOCK_WHAT} />
      </span>
    </nav>
  );
}
