// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
// The bar across the top: the breadcrumbs, the set's name over the song's, whether the set is saved, and the clock,
// which the lights' loop moves.
import type { TopBarDescription } from '../generated/descriptions';

export function TopBar({ bar }: { bar: TopBarDescription | null }) {
  return (
    <header class="top-bar">
      {bar && (
        <>
          <nav class="breadcrumbs">
            {bar.breadcrumbs.map((crumb) => (
              <span class="crumb">{crumb}</span>
            ))}
          </nav>
          <div class="names">
            <span class="set-name">{bar.set_text}</span>
            <span class="song-name">{bar.song_text}</span>
          </div>
          <span class="saved">{bar.saved_text}</span>
          <span class="clock">{bar.clock_text}</span>
        </>
      )}
    </header>
  );
}
