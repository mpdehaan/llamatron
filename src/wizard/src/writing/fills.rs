// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! The fill that ends a section into the next (WIZ-26, WIZ-58), sized by the join (WIZ-26.17, from the drumming
//! research's verified table): into a chorus a beat, on beat 4, or two beats from a bridge or a solo; out of a chorus
//! none, the next section's drop in loudness enough; elsewhere a beat where the music grows louder, else none. In the
//! section's last bar each drum plays its groove until the fill, then the snare and the toms play it, growing louder,
//! the kick keeping its stroke on the fill's first eighth while the cymbals and the hand percussion stop. Two fills take
//! turns, so that the same fill never comes twice running.

use crate::chart::Part;
use crate::drums::DrumTrack;
use crate::subgenre::EIGHTHS_IN_A_BAR;
use crate::writing::figure::{Figure, Sound, Stroke};
use crate::writing::kit::{KitPiece, HIGH_TOM, LOW_TOM, MIDDLE_TOM, SNARE};

/// The eighths of the longest fill, two beats, which a shorter fill is the end of.
const FILL_EIGHTHS: usize = 4;
/// The eighths a fill of a beat lasts.
const ONE_BEAT: usize = 2;
/// How hard each eighth of the longest fill is struck, growing into the next section.
const FILL_STRENGTH: [i64; FILL_EIGHTHS] = [96, 104, 112, 122];
/// The two fills, each the piece struck on each of its eighths.
const SNARE_INTO_TOMS: [KitPiece; FILL_EIGHTHS] = [SNARE, SNARE, HIGH_TOM, LOW_TOM];
const DOWN_THE_TOMS: [KitPiece; FILL_EIGHTHS] = [SNARE, HIGH_TOM, MIDDLE_TOM, LOW_TOM];

/// How long a fill lasts.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum FillSize {
    OneBeat,
    TwoBeats,
}

impl FillSize {
    fn eighths(self) -> usize {
        match self {
            FillSize::OneBeat => ONE_BEAT,
            FillSize::TwoBeats => FILL_EIGHTHS,
        }
    }

    /// The eighth of the bar the fill starts on.
    fn start(self) -> usize {
        EIGHTHS_IN_A_BAR - self.eighths()
    }
}

/// Whether the music grows louder across a join.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Loudness {
    Rising,
    Level,
    Falling,
}

/// A join between two sections: the part that ends, the part that follows, and how the loudness moves.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Join {
    pub from: Part,
    pub to: Part,
    pub loudness: Loudness,
}

impl Join {
    /// The fill the join asks for, or none.
    pub fn fill_size(self) -> Option<FillSize> {
        let into_a_chorus = self.to == Part::Chorus && self.from != Part::Chorus;
        if into_a_chorus {
            return Some(into_a_chorus_from(self.from));
        }
        let rising = self.loudness == Loudness::Rising;
        (self.from != Part::Chorus && rising).then_some(FillSize::OneBeat)
    }
}

/// The fill into a chorus: two beats from a bridge or a solo, which detour from the song, a beat from anything else.
fn into_a_chorus_from(from: Part) -> FillSize {
    if matches!(from, Part::Bridge | Part::Solo) {
        FillSize::TwoBeats
    } else {
        FillSize::OneBeat
    }
}

/// A fill the drums play into the next section.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Fill {
    SnareIntoToms,
    DownTheToms,
}

const FILLS: [Fill; 2] = [Fill::SnareIntoToms, Fill::DownTheToms];

impl Fill {
    /// The fill at the end of a section, by the section's place in the song: the two take turns.
    pub fn at(place: usize) -> Fill {
        FILLS[place % FILLS.len()]
    }

    fn pieces(self) -> [KitPiece; FILL_EIGHTHS] {
        match self {
            Fill::SnareIntoToms => SNARE_INTO_TOMS,
            Fill::DownTheToms => DOWN_THE_TOMS,
        }
    }
}

/// A fill as played: which of the two, and how long.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct PlayedFill {
    pub fill: Fill,
    pub size: FillSize,
}

/// The bar a drum track plays to end a section in a fill: its groove until the fill, then its own strokes of the
/// fill; None for the crash, which waits for the next section's first beat.
pub fn fill_bar(track: DrumTrack, groove: &Figure, played: PlayedFill) -> Option<Figure> {
    if track == DrumTrack::Crash {
        return None;
    }
    Some(Figure::of_eighths(|place| {
        stroke_at(track, groove, played, place)
    }))
}

/// A drum's stroke at an eighth of the fill's bar: its groove's before the fill starts, its piece of the fill after,
/// the kick keeping its groove's stroke on the fill's first eighth.
fn stroke_at(
    track: DrumTrack,
    groove: &Figure,
    played: PlayedFill,
    place: usize,
) -> Option<Stroke> {
    let start = played.size.start();
    let grooved = groove.steps.get(place).copied().flatten();
    if place < start || (track == DrumTrack::Kick && place == start) {
        return grooved;
    }
    let into = place - start + FILL_EIGHTHS - played.size.eighths();
    let piece = played.fill.pieces()[into];
    strikes(track, piece).then_some(Stroke::struck(Sound::Drum(piece), FILL_STRENGTH[into]))
}

/// Whether a track strikes a piece of the kit in a fill: the snare its own, the toms theirs, the rest nothing.
fn strikes(track: DrumTrack, piece: KitPiece) -> bool {
    match track {
        DrumTrack::Snare => piece == SNARE,
        DrumTrack::Toms => piece != SNARE,
        DrumTrack::Kick
        | DrumTrack::Clap
        | DrumTrack::Hats
        | DrumTrack::Ride
        | DrumTrack::Crash
        | DrumTrack::Tambourine
        | DrumTrack::Cowbell => false,
    }
}
