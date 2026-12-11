// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
// The bar across the top: the program's name above the sidebar, which goes home to Arrange; the set's name over the
// song's, whether the set is saved; then, at its right, the clock on a pane of glass, which the lights' loop moves,
// and the Play and Stop buttons, each saying under the pointer what it does with its key, Play lit while playing.
import type { TopBarDescription } from '../generated/descriptions';
import { ICONS, Icon } from '../icons';

export function TopBar({ bar }: { bar: TopBarDescription | null }) {
  return (
    <header class="top-bar">
      {bar && (
        <>
          <a class="home" data-target={bar.home.target}>
            {bar.home.title}
          </a>
          <div class="names">
            <span class="set-name">{bar.set_text}</span>
            <span class="song-name">{bar.song_text}</span>
          </div>
          <span class="saved">{bar.saved_text}</span>
          <span class="clock">{bar.clock_text}</span>
          <span class={bar.is_playing ? 'transport lit' : 'transport'} data-target={bar.play.target} title={bar.play.title}>
            <Icon icon={ICONS.play} />
          </span>
          <span class="transport" data-target={bar.stop.target} title={bar.stop.title}>
            <Icon icon={ICONS.stop} />
          </span>
        </>
      )}
    </header>
  );
}
