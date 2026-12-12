// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
// The bar across the top: the program's name above the sidebar, which goes home to Arrange; the set's name, the
// song's and whether the set is saved, side by side on one line; then, filling from the bar's right, the top bar's
// buttons (Preview pattern, where a pattern can be previewed, Play or Listen, Stop and Silence) and last, farthest
// right, the clock on a pane of glass, which the lights' loop moves; a button that is not shown moves nothing at its
// right.
import type { TopBarDescription } from '../generated/descriptions';
import { ButtonBar } from '../widgets/ButtonBar';

export function TopBar({ bar }: { bar: TopBarDescription | null }) {
  return (
    <header class="top-bar">
      {bar && (
        <>
          <a class="home" data-target={bar.home.target} title={bar.home.hint}>
            {bar.home.title}
          </a>
          <div class="names">
            <span class="set-name">{bar.set_text}</span>
            <span class="song-name">{bar.song_text}</span>
            <span class="saved">{bar.saved_text}</span>
          </div>
          <ButtonBar buttons={bar.buttons} />
          <span class="clock">{bar.clock_text}</span>
        </>
      )}
    </header>
  );
}
