// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
// The bar under the top bar, the same on every page: the llama with its word, a button that shows Arrange, lit while
// Arrange is shown; after it a button for each thing that belongs to the page; and at its right end two stacks of two
// buttons, those of the MIDI Input and the squares of Help and of the legend.
import { BUTTON_STACK, CONTEXT_BAR, CONTEXT_CELL, CURSOR } from '../classNames';
import {
  AvailabilityValues,
  KeyRegionValues,
  type UiBarButton,
  type UiButtonFace,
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

/** The style sheet's token of the characters of the widest text a face can show, whose room its text takes. */
const FACE_CELLS_TOKEN = '--face-cells';

function ButtonFace({ face }: { face: UiButtonFace }) {
  return (
    <>
      <Icon icon={ICON_DRAWINGS[face.icon]} />
      <span class="face-text" style={{ [FACE_CELLS_TOKEN]: face.widest_cells }}>
        {face.text}
      </span>
    </>
  );
}

function StackedButton({ button, isUnderCursor }: { button: UiBarButton; isUnderCursor: boolean }) {
  const isOn = button.availability === AvailabilityValues.Active;
  const sign = button.icon ? <Icon icon={ICON_DRAWINGS[button.icon]} /> : button.title;
  return (
    <span class={buttonClass('stacked-button', isOn, isUnderCursor)} data-action={button.action} title={button.hint}>
      {button.face ? <ButtonFace face={button.face} /> : sign}
    </span>
  );
}

type ButtonStackShown = { own: string; buttons: UiBarButton[]; first: number; cursor: number | null };

/** `first` is the place that the bar's cursor counts for the stack's upper button. */
function ButtonStack({ own, buttons, first, cursor }: ButtonStackShown) {
  return (
    <div class={`${BUTTON_STACK} ${own}`}>
      {buttons.map((button, at) => (
        <StackedButton button={button} isUnderCursor={cursor === first + at} key={button.action} />
      ))}
    </div>
  );
}

/** The bar's cursor counts the llama, then the things, then the stacks' buttons. The stacks are outside the region that a
 * click gives the keys to, since the squares act on the page or dialog that has the keys. */
export function ContextBar({ bar }: { bar: UiContextBarDescription | null }) {
  const [midiButtons, squares] = [bar?.midi_buttons ?? [], bar?.squares ?? []];
  const firstMidiButton = (bar?.places.length ?? 0) + 1;
  const firstSquare = firstMidiButton + midiButtons.length;
  const cursor = bar?.cursor ?? null;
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
      <ButtonStack own="midi-buttons" buttons={midiButtons} first={firstMidiButton} cursor={cursor} />
      <ButtonStack own="squares" buttons={squares} first={firstSquare} cursor={cursor} />
    </nav>
  );
}
