// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
// What the last input told, in a small box at the bottom center of the glass until the next input: over the page, right
// above the legend, or above the buttons that are there, since it covers no button; it takes no key and no press.
import { useEffect, useLayoutEffect, useRef } from 'preact/hooks';
import { GLASS_STACK, STATUS } from '../classNames';
import type { StatusMessage } from '../generated/descriptions';
import { ICONS, Icon } from '../icons';
import { CutPath } from '../widgets/CutText';
import { LEGEND_LINE } from './Legend';
import { isSeen, shownGlass } from './shownGlass';

/** What a click presses: every button, and the places of Arrange that add. */
const BUTTONS = '[data-action], .arrange-grid .add';
/** What moves the buttons without a new description: the window at another size, and the end of a page's slide. */
const MOVES = ['resize', 'animationend'];
/** The style sheet's token of how far the box's foot is above that of the glass. */
const FOOT_TOKEN = '--status-foot';

/** The top of the first button that a box with its foot at a height would cover; none where it covers none. */
function coveredTop(buttons: DOMRect[], box: DOMRect, foot: number): number | null {
  const covered = buttons.filter((button) => button.top < foot && button.bottom > foot - box.height);
  return covered.length > 0 ? Math.min(...covered.map((button) => button.top)) : null;
}

/** Put the box right above the legend, or above the page's foot where no legend shows, and then above each button that
 * it would cover there. */
function placeAboveButtons(box: HTMLElement): void {
  const page = document.querySelector(`.${GLASS_STACK}`)?.getBoundingClientRect();
  const glass = box.parentElement?.getBoundingClientRect();
  if (!page || !glass) {
    return;
  }
  const own = box.getBoundingClientRect();
  const gap = Number.parseFloat(getComputedStyle(box).columnGap);
  const buttons = [...document.querySelectorAll(BUTTONS)].flatMap((button) => {
    const at = button.getBoundingClientRect();
    return at.left < own.right && at.right > own.left && isSeen(button) ? [at] : [];
  });
  const legend = shownGlass()?.querySelector(`.${LEGEND_LINE}`)?.getBoundingClientRect();
  let foot = (legend?.top ?? page.bottom) - gap;
  for (let top = coveredTop(buttons, own, foot); top !== null; top = coveredTop(buttons, own, foot)) {
    foot = top - gap;
  }
  box.style.setProperty(FOOT_TOKEN, `${glass.bottom - foot}px`);
}

/** The message, a refusal in reverse video with its mark; nothing where nothing is told. */
export function MessageBox({ status }: { status: StatusMessage | null }) {
  const box = useRef<HTMLDivElement>(null);
  const place = () => {
    if (box.current) {
      placeAboveButtons(box.current);
    }
  };
  // Each description may move what is under the box.
  useLayoutEffect(place);
  useEffect(() => {
    // In the next frame the page that slid away is gone from over the one shown.
    const placeNext = () => {
      requestAnimationFrame(place);
    };
    MOVES.forEach((move) => {
      window.addEventListener(move, placeNext);
    });
    return () => {
      MOVES.forEach((move) => {
        window.removeEventListener(move, placeNext);
      });
    };
  }, []);
  return status?.text ? (
    <div class={status.is_refusal ? `${STATUS} refusal` : STATUS} ref={box}>
      {status.is_refusal && <Icon icon={ICONS.refusal} />}
      <CutPath text={status.text} />
    </div>
  ) : null;
}
