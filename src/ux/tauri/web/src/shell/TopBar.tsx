// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
// The bar of buttons across the top of the glass, from its left: the set's file name, in a frame of its own width cut at
// its right with "…", the whole name under the pointer, so that nothing after it moves; the set's buttons, as the model
// lists them (TOP_BAR_SET); the song's button, in two parts, the song's name, which opens the song's settings, and its
// ▾, which drops down the set's songs; the buttons of the sidebar's lists (TOP_BAR_LISTS), that of the open list lit;
// and at the bar's right end the buttons that play and the program's own (TOP_BAR). Each button is its icon alone, its
// words under the pointer (the style sheet's). While the keys are on the bar, the button under their cursor has the
// cursor's outline.
import type { ComponentChildren } from 'preact';
import { CURSOR, SONG_BUTTON, TOP_BAR } from '../classNames';
import type { Command, UiBarButton, UiSongButton, UiTopBarDescription } from '../generated/descriptions';
import { ButtonBar } from '../widgets/ButtonBar';
import { CutText } from '../widgets/CutText';

/** One part of the song's button, with the cursor's outline while under the keys' cursor: its action, what it says under
 * the pointer, and what it shows. */
function SongPart({
  part,
  own,
  cursor,
  children,
}: {
  part: UiBarButton | null;
  own: string;
  cursor: Command | null;
  children: ComponentChildren;
}) {
  if (!part) {
    return null;
  }
  return (
    <span class={part.action === cursor ? `${own} ${CURSOR}` : own} data-action={part.action} title={part.hint}>
      {children}
    </span>
  );
}

function Song({ song, cursor }: { song: UiSongButton; cursor: Command | null }) {
  return (
    <span class={SONG_BUTTON}>
      <SongPart part={song.settings} own="song-name" cursor={cursor}>
        <CutText text={song.name} />
      </SongPart>
      <SongPart part={song.songs} own="song-list" cursor={cursor}>
        <span class="picker-mark" />
      </SongPart>
    </span>
  );
}

export function TopBar({ bar }: { bar: UiTopBarDescription | null }) {
  return (
    <header class={TOP_BAR}>
      {bar && (
        <>
          <span class="set-name">
            <CutText text={bar.set_name} />
          </span>
          <ButtonBar buttons={bar.set_buttons} cursor={bar.cursor} />
          <Song song={bar.song} cursor={bar.cursor} />
          <ButtonBar buttons={bar.list_buttons} cursor={bar.cursor} />
          <ButtonBar buttons={bar.buttons} cursor={bar.cursor} />
        </>
      )}
    </header>
  );
}
