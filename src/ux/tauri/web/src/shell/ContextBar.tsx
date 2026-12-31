// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
// The bar across the foot of the glass, the same on every page: the llama with its word, a button that shows Arrange,
// lit while Arrange is shown; after it a button for each thing that belongs to the page; and at its right end the
// squares of Help and of the legend, one over the other.
import { CONTEXT_BAR, CONTEXT_CELL, CONTEXT_SQUARE, CURSOR } from '../classNames';
import {
  AvailabilityValues,
  KeyRegionValues,
  type UiBarButton,
  type UiContextBarDescription,
  type UiContextCell,
} from '../generated/descriptions';
import { ICON_DRAWINGS, Icon } from '../icons';
import { CutText } from '../widgets/CutText';

function buttonClass(own: string, isShown: boolean, isUnderCursor: boolean): string {
  return [own, isShown && 'shown', isUnderCursor && CURSOR].filter(Boolean).join(' ');
}

type LlamaButton = { button: UiBarButton; word: string; isOnArrange: boolean; isUnderCursor: boolean };

function Llama({ button, word, isOnArrange, isUnderCursor }: LlamaButton) {
  return (
    <span class={buttonClass('llama', isOnArrange, isUnderCursor)} data-action={button.action} title={button.hint}>
      {button.icon && <Icon icon={ICON_DRAWINGS[button.icon]} />}
      {word}
    </span>
  );
}

function Cell({ cell, isUnderCursor }: { cell: UiContextCell; isUnderCursor: boolean }) {
  return (
    <span class={buttonClass(CONTEXT_CELL, cell.is_shown, isUnderCursor)} data-target={cell.target}>
      <Icon icon={ICON_DRAWINGS[cell.icon]} />
      <span class="context-words">
        <span class="context-kind">{cell.kind}</span>
        <CutText text={cell.name} />
      </span>
    </span>
  );
}

function Square({ square, isUnderCursor }: { square: UiBarButton; isUnderCursor: boolean }) {
  const isOn = square.availability === AvailabilityValues.Active;
  return (
    <span class={buttonClass(CONTEXT_SQUARE, isOn, isUnderCursor)} data-action={square.action} title={square.hint}>
      {square.icon ? <Icon icon={ICON_DRAWINGS[square.icon]} /> : square.title}
    </span>
  );
}

/** The bar's cursor counts the llama, then the things, then the squares. The squares are outside the region that a click
 * gives the keys to, since they act on the page or dialog that has the keys. */
export function ContextBar({ bar }: { bar: UiContextBarDescription | null }) {
  const firstSquare = (bar?.places.length ?? 0) + 1;
  return (
    <nav class={CONTEXT_BAR}>
      <div class="context-places" data-keys={KeyRegionValues.ContextBar}>
        {bar?.llama && (
          <Llama
            button={bar.llama}
            word={bar.llama_word}
            isOnArrange={bar.is_on_arrange}
            isUnderCursor={bar.cursor === 0}
          />
        )}
        {bar?.places.map((cell, place) => (
          <Cell cell={cell} isUnderCursor={bar.cursor === place + 1} key={cell.target} />
        ))}
      </div>
      <div class="context-squares">
        {bar?.squares.map((square, place) => (
          <Square square={square} isUnderCursor={bar.cursor === firstSquare + place} key={square.action} />
        ))}
      </div>
    </nav>
  );
}
