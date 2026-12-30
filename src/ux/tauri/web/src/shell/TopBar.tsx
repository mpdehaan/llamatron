// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
// The bar of buttons across the top of the glass, each group of them where the style sheet places it. A button is its
// icon alone, its words under the pointer, but the one with the song's name, which ends in the mark of a picker. The
// set's file name and the song's are each cut at the right with "…" where they are too long, the whole name under the
// pointer.
import type { ComponentChildren } from 'preact';
import { CURSOR, SET_NAME, SONG_BUTTON, TOP_BAR } from '../classNames';
import type { Command, UiBarButton, UiCurrentSong, UiTopBarDescription } from '../generated/descriptions';
import { ButtonBar } from '../widgets/ButtonBar';
import { CutText } from '../widgets/CutText';

/** A name with the button that touches it, one outline between the two. */
function Joined({ children }: { children: ComponentChildren }) {
  return <span class="joined">{children}</span>;
}

/** A bar of one button; nothing where it is not shown. */
function OneButton({ button, cursor }: { button: UiBarButton | null; cursor: Command | null }) {
  return button && <ButtonBar buttons={[button]} cursor={cursor} />;
}

function SongsButton({ song, cursor }: { song: UiCurrentSong; cursor: Command | null }) {
  const { songs_button: button, name } = song;
  return (
    button && (
      <span
        class={button.action === cursor ? `${SONG_BUTTON} ${CURSOR}` : SONG_BUTTON}
        data-action={button.action}
        title={button.hint}
      >
        <CutText text={name} />
        <span class="picker-mark" />
      </span>
    )
  );
}

export function TopBar({ bar }: { bar: UiTopBarDescription | null }) {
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
            <SongsButton song={bar.song} cursor={bar.cursor} />
          </Joined>
          <ButtonBar buttons={bar.list_buttons} cursor={bar.cursor} />
          <ButtonBar buttons={bar.program_buttons} cursor={bar.cursor} />
          <ButtonBar buttons={bar.play_buttons} cursor={bar.cursor} />
        </>
      )}
    </header>
  );
}
