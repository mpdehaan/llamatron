// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! The fill that ends a section into the next (WIZ-26, WIZ-58): in the section's last bar each drum plays its
//! groove for its first half, then the snare and the toms play the second half, growing louder, while the kick, the
//! cymbals and the hand percussion stop; the next section lands with the crash and the kick on its first beat. Two
//! fills take turns, so that the same fill never comes twice running, and each lasts half a bar.

use crate::drums::DrumTrack;
use crate::writing::figure::{Figure, Sound, Stroke};
use crate::writing::kit::{KitPiece, HIGH_TOM, LOW_TOM, MIDDLE_TOM, SNARE};

/// The eighth the fill starts on, beat 3, and the eighths it lasts: half a bar.
const FILL_START: usize = 4;
const FILL_EIGHTHS: usize = 4;
/// How hard each eighth of the fill is struck, growing into the next section.
const FILL_STRENGTH: [i64; FILL_EIGHTHS] = [96, 104, 112, 122];
/// The two fills, each the piece struck on each of its eighths.
const SNARE_INTO_TOMS: [KitPiece; FILL_EIGHTHS] = [SNARE, SNARE, HIGH_TOM, LOW_TOM];
const DOWN_THE_TOMS: [KitPiece; FILL_EIGHTHS] = [SNARE, HIGH_TOM, MIDDLE_TOM, LOW_TOM];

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

/// The bar a drum track plays to end a section in a fill: the first half of its groove, then its own strokes of the
/// fill; None for the crash, which waits for the next section's first beat.
pub fn fill_bar(track: DrumTrack, groove: &Figure, fill: Fill) -> Option<Figure> {
    if track == DrumTrack::Crash {
        return None;
    }
    let pieces = fill.pieces();
    Some(Figure::of_eighths(|place| {
        stroke_at(track, groove, &pieces, place)
    }))
}

/// A drum's stroke at an eighth of the fill's bar: its groove's before the fill starts, its piece of the fill after.
fn stroke_at(
    track: DrumTrack,
    groove: &Figure,
    pieces: &[KitPiece; FILL_EIGHTHS],
    place: usize,
) -> Option<Stroke> {
    if place < FILL_START {
        return groove.steps.get(place).copied().flatten();
    }
    let piece = pieces[place - FILL_START];
    strikes(track, piece).then_some(Stroke::struck(
        Sound::Drum(piece),
        FILL_STRENGTH[place - FILL_START],
    ))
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
