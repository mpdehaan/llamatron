// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
// The bar of buttons across the top of the glass, each group of them where the style sheet places it, with the clock
// before those that play. A button is its icon alone, its words under the pointer, but the one with the song's name,
// which ends in the mark of a picker, and the one with its tempo. The set's file name and the song's are each cut at the
// right with "…" where they are too long, the whole name under the pointer.
import type { ComponentChildren } from 'preact';
import { useLayoutEffect } from 'preact/hooks';
import { send } from '../bridge';
import { CLOCK, CLOCK_TIME, CLOCK_WHAT, CURSOR, SET_NAME, SONG_BUTTON, TEMPO_BUTTON, TOP_BAR } from '../classNames';
import { type Command, type UiBarButton, type UiTopBarDescription, UiUserInputKinds } from '../generated/descriptions';
import { ButtonBar } from '../widgets/ButtonBar';
import { CutText } from '../widgets/CutText';

/** The style sheet's token of the least width of a window that has room for the program's own buttons. */
const PROGRAM_BUTTONS_WIDTH_TOKEN = '--program-buttons-window-width';
/** The event of a width the window crossed. */
const WIDTH_CROSSED = 'change';

/** A name with the buttons that touch it, one outline between two. */
function Joined({ children }: { children: ComponentChildren }) {
  return <span class="joined">{children}</span>;
}

/** A bar of one button; nothing where it is not shown. */
function OneButton({ button, cursor }: { button: UiBarButton | null; cursor: Command | null }) {
  return button && <ButtonBar buttons={[button]} cursor={cursor} />;
}

/** A button that shows a value of the song in place of an icon; nothing where it is not shown. */
function SongButton({ button, cursor, className, children }: SongButtonShown) {
  return (
    button && (
      <span
        class={button.action === cursor ? `${className} ${CURSOR}` : className}
        data-action={button.action}
        title={button.hint}
      >
        {children}
      </span>
    )
  );
}

type SongButtonShown = {
  button: UiBarButton | null;
  cursor: Command | null;
  className: string;
  children: ComponentChildren;
};

/** The clock, which the lights' loop writes (lights.ts). */
function Clock() {
  return (
    <span class={CLOCK}>
      <span class={CLOCK_TIME} />
      <span class={CLOCK_WHAT} />
    </span>
  );
}

/** Tells Rust whether the window is wide enough for the program's own buttons, now and whenever that changes. */
function useTopBarRoom(): void {
  useLayoutEffect(() => {
    const style = getComputedStyle(document.documentElement);
    const wide = window.matchMedia(`(min-width: ${style.getPropertyValue(PROGRAM_BUTTONS_WIDTH_TOKEN)})`);
    const tell = () => {
      send({ kind: UiUserInputKinds.TopBarRoom, has_program_buttons: wide.matches });
    };
    tell();
    wide.addEventListener(WIDTH_CROSSED, tell);
    return () => {
      wide.removeEventListener(WIDTH_CROSSED, tell);
    };
  }, []);
}

export function TopBar({ bar }: { bar: UiTopBarDescription | null }) {
  useTopBarRoom();
  return (
    <header class={TOP_BAR}>
      {bar && (
        <>
          <ButtonBar buttons={bar.set_buttons} cursor={bar.cursor} />
          <Joined>
            <span class={SET_NAME}>
              <CutText text={bar.set_name} />
            </span>
            <OneButton button={bar.save_button} cursor={bar.cursor} />
          </Joined>
          <OneButton button={bar.global_button} cursor={bar.cursor} />
          <ButtonBar buttons={bar.file_buttons} cursor={bar.cursor} />
          <Joined>
            <OneButton button={bar.song.page_button} cursor={bar.cursor} />
            <SongButton button={bar.song.songs_button} cursor={bar.cursor} className={SONG_BUTTON}>
              <CutText text={bar.song.name} />
              <span class="picker-mark" />
            </SongButton>
            <SongButton button={bar.song.tempo_button} cursor={bar.cursor} className={TEMPO_BUTTON}>
              {bar.song.tempo_text}
            </SongButton>
          </Joined>
          <ButtonBar buttons={bar.list_buttons} cursor={bar.cursor} />
          {bar.program_buttons.length > 0 && <ButtonBar buttons={bar.program_buttons} cursor={bar.cursor} />}
          <Clock />
          <ButtonBar buttons={bar.play_buttons} cursor={bar.cursor} />
        </>
      )}
    </header>
  );
}
