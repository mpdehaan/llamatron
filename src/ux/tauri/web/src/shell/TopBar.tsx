// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
// The bar across the top, from its left: the program's name above the sidebar, the box's power button (Boot.tsx), a
// key with the power icon after the name; the
// set's file name, red while the set
// has changes not saved, in a box of its own width cut at its right, so that nothing after it moves; right beside it
// the song's button, split in two at a width of its own: its main part the song's name, red while the song has changes
// not saved, cut at its right, opening the song's settings, and its ▾ dropping down the set's songs; the set's buttons
// (its File/Global page, Open, Save, Export, the Song wizard), these middle controls in yellow; then, filling from the
// bar's right, the buttons that play (Preview
// pattern, where a pattern can be previewed, Play or Listen, Stop and Silence) and Keys; and last, farthest right, the
// clock on a pane of glass, which the lights' loop moves. Each button is its icon alone, its words under the pointer
// (the style sheet's). A button that is not shown moves nothing at its right. While
// the keys are on the bar, the button under their cursor is ringed in the cursor's color.
import type { ComponentChildren } from 'preact';
import type { UiActionId, UiBarButton, UiSongButton, UiTopBarDescription } from '../generated/descriptions';
import { ICONS, Icon } from '../icons';
import { ButtonBar } from '../widgets/ButtonBar';

/** A thing's classes: its own, red while what it names has changes not saved, ringed while under the keys' cursor. */
function marked(own: string, isUnsaved: boolean, isCursor: boolean): string {
  return [own, isUnsaved && 'unsaved', isCursor && 'cursor'].filter(Boolean).join(' ');
}

/** One part of the song's button: its action, what it says under the pointer, and what it shows. */
function SongPart({ part, own, isUnsaved, cursor, children }: {
  part: UiBarButton | null;
  own: string;
  isUnsaved: boolean;
  cursor: UiActionId | null;
  children: ComponentChildren;
}) {
  if (!part) return null;
  return (
    <span class={marked(own, isUnsaved, part.action === cursor)} data-action={part.action} title={part.hint}>
      {children}
    </span>
  );
}

function Song({ song, cursor }: { song: UiSongButton; cursor: UiActionId | null }) {
  return (
    <span class="song-button">
      <SongPart part={song.settings} own="song-name" isUnsaved={song.is_unsaved} cursor={cursor}>
        {song.name}
      </SongPart>
      <SongPart part={song.songs} own="song-list" isUnsaved={false} cursor={cursor}>
        <span class="picker-mark" />
      </SongPart>
    </span>
  );
}

export function TopBar({ bar }: { bar: UiTopBarDescription | null }) {
  return (
    <header class="top-bar">
      {bar && (
        <>
          <span
            class={marked('home', false, bar.power?.action === bar.cursor)}
            data-action={bar.power?.action}
            title={bar.power?.hint}
          >
            {bar.home.title}
            <Icon icon={ICONS.power} />
          </span>
          <span class={marked('set-name', bar.is_set_unsaved, false)}>{bar.set_name}</span>
          <Song song={bar.song} cursor={bar.cursor} />
          <ButtonBar buttons={bar.set_buttons} cursor={bar.cursor} />
          <ButtonBar buttons={bar.buttons} cursor={bar.cursor} />
          <span class="clock">{bar.clock_text}</span>
        </>
      )}
    </header>
  );
}
