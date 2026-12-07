// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! The kinds of song (Covach, "Form in Rock Music: A Primer"; de Clercq 2012; Danielsen, *Presence and Pleasure*;
//! Butler, *Unlocking the Groove*): what a song's sections are and where its hook lives. A subgenre names the kinds
//! its songs are, with shares, and the writers ask for the kind, never the genre (WIZ-59.51).

/// A kind of song.
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord)]
pub enum SongKind {
    /// A verse and a chorus with chords of their own; the hook in the chorus, most often its first line.
    ContrastingVerseAndChorus,
    /// A verse and a chorus over one loop of chords, set apart by the tune, its height and the band alone.
    VerseAndChorusOnOneLoop,
    /// One main section whose last line, or first, is the refrain and the hook; a bridge the far contrast.
    VerseWithRefrain,
    /// Three lines of four bars, over and over; the hook the third line, or a riff through all twelve bars.
    TwelveBar,
    /// One or two chords; the groove is the hook, and the tune a chant set in its gaps.
    GrooveAndChant,
    /// Layers entering and leaving over a loop, built toward a drop.
    BuildAndDrop,
    /// Layers on a level terrace of small changes, with no great arrival.
    LayersOnATerrace,
    /// Loops of unequal length drifting under a still harmony, with no blocks and no hook.
    Drift,
}

impl SongKind {
    /// Whether the song's hook is a refrain at the end of its verse, with no chorus of its own.
    pub fn has_refrain(self) -> bool {
        self == SongKind::VerseWithRefrain
    }

    /// Whether the song has a chorus section of its own, apart from its verse.
    pub fn has_chorus(self) -> bool {
        matches!(
            self,
            SongKind::ContrastingVerseAndChorus | SongKind::VerseAndChorusOnOneLoop
        )
    }
}
