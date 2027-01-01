// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
// The line about a clip: the label of its patterns, each name in a box joined to the box of its count, then the button
// that adds a pattern, and at the right end the buttons that open windows. The row shows the run of whole patterns
// that fits, as a row of tabs does, with a chevron at each end that has more past it.
import { CURSOR } from '../classNames';
import type {
  UiDragDescription,
  UiPatternRow,
  UiPlacedButton,
  UiPlacedPattern,
  UiTargetId,
  UiTitledButton,
} from '../generated/descriptions';
import { PlacedButtonBar } from './ButtonBar';
import { Chevron } from './Chevron';
import { DOWN, dragMarks, LANDING_BAR, landingBeside } from './dragMarks';
import { itemWithCursor, PATTERN_ROW, useFittedRow } from './scrolling';

/** The class of the whole line. */
const PATTERN_LINE = 'pattern-line';

/** The class of a pattern in the row, its name and its count. */
export const PLACED_PATTERN = 'placed-pattern';

/** As a kept item, none: the row shows what it showed. */
const NO_ITEM = -1;

type UiPatternRowShown = { row: UiPatternRow; cursor: UiTargetId | null; drag: UiDragDescription | null };

function classesOf(name: string, marks: Record<string, boolean>): string {
  return [name, ...Object.entries(marks).flatMap(([mark, isMarked]) => (isMarked ? [mark] : []))].join(' ');
}

type UiPlacedPatternShown = { pattern: UiPlacedPattern } & Omit<UiPatternRowShown, 'row'>;

function LandingBar({ target, drag }: { target: UiTargetId; drag: UiDragDescription | null }) {
  const beside = landingBeside(target, drag);
  return beside === null ? null : <span class={`${LANDING_BAR} ${DOWN} ${beside}`} />;
}

function PlacedPattern({ pattern, cursor, drag }: UiPlacedPatternShown) {
  const { target, name, count } = pattern;
  const nameClass = classesOf('pattern-name', { chosen: pattern.is_chosen, [CURSOR]: target === cursor });
  return (
    <span class={PLACED_PATTERN}>
      <LandingBar target={target} drag={drag} />
      <span class={[nameClass, ...dragMarks(target, drag)].join(' ')} data-target={target}>
        {name}
      </span>
      <span class={classesOf('pattern-count', { [CURSOR]: count.target === cursor })} data-target={count.target}>
        {count.value_text}
      </span>
    </span>
  );
}

type UiAddingButtonShown = { adding: UiTitledButton } & Omit<UiPatternRowShown, 'row'>;

function AddingButton({ adding: { target, title }, cursor, drag }: UiAddingButtonShown) {
  return (
    <span class={classesOf('add-pattern', { [CURSOR]: target === cursor })} data-target={target}>
      <LandingBar target={target} drag={drag} />
      {title}
    </span>
  );
}

/** The item that the row shows whatever else fits: the cursor's, or the chosen pattern. During a drag, which scrolls the
 * row, none is. */
function itemToShow({ row, drag }: UiPatternRowShown): (items: Element[]) => number {
  if (drag !== null) {
    return () => NO_ITEM;
  }
  return (items) => {
    const underCursor = itemWithCursor(items);
    return underCursor >= 0 ? underCursor : row.patterns.findIndex((pattern) => pattern.is_chosen);
  };
}

export function PatternRow({ row, buttons, cursor, drag }: UiPatternRowShown & { buttons: UiPlacedButton[] }) {
  const area = useFittedRow<HTMLDivElement>(itemToShow({ row, cursor, drag }), row);
  return (
    <div class={PATTERN_LINE}>
      <span class="pattern-list-label">{row.label}</span>
      <div class={PATTERN_ROW}>
        <Chevron end="before" />
        <div class="patterns" ref={area}>
          {row.patterns.map((pattern) => (
            <PlacedPattern pattern={pattern} cursor={cursor} drag={drag} />
          ))}
          <AddingButton adding={row.adding} cursor={cursor} drag={drag} />
        </div>
        <Chevron end="after" />
      </div>
      <PlacedButtonBar buttons={buttons} cursor={cursor} />
    </div>
  );
}
