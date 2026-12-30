// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
// The bar of buttons across the top of the glass, from its left: the set's file name, in a frame of its own width cut at
// its right with "…", the whole name under the pointer, so that nothing after it moves, with the gear joined to its
// right end, which opens the global settings; the set's buttons, as the model lists them (TOP_BAR_SET); the song's
// button, its icon, the song's name and its ▾, which drops down the set's songs wherever it is pressed; the buttons of
// the sidebar's lists (TOP_BAR_LISTS), that of the open list lit; and at the bar's right end the program's own buttons
// and those that play (TOP_BAR). Each button but the song's is its icon alone, its words under the pointer (the style
// sheet's). While the keys are on the bar, the button under their cursor has the cursor's outline.
import { CURSOR, SET_NAME, SONG_BUTTON, TOP_BAR } from '../classNames';
import type { Command, UiSongButton, UiTopBarDescription } from '../generated/descriptions';
import { ICON_DRAWINGS, Icon } from '../icons';
import { ButtonBar } from '../widgets/ButtonBar';
import { CutText } from '../widgets/CutText';

/** The song's button, with the cursor's outline while under the keys' cursor. */
function Song({ song, cursor }: { song: UiSongButton; cursor: Command | null }) {
  const { button, name } = song;
  return (
    button && (
      <span
        class={button.action === cursor ? `${SONG_BUTTON} ${CURSOR}` : SONG_BUTTON}
        data-action={button.action}
        title={button.hint}
      >
        {button.icon && <Icon icon={ICON_DRAWINGS[button.icon]} />}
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
          <span class="set-file">
            <span class={SET_NAME}>
              <CutText text={bar.set_name} />
            </span>
            {bar.global_button && <ButtonBar buttons={[bar.global_button]} cursor={bar.cursor} />}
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
