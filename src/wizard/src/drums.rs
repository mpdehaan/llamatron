// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! A subgenre's drummer: a bar for each of four states, light to full, each a different thing to strike (WIZ-26.4),
//! and the Energy at which the drummer enters each. Each piece of the kit plays on a track of its own (SW13).

use crate::band::{State, STATES, STATE_COUNT};
use crate::touch::Beats;

/// A piece of the kit.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Drum {
    Kick,
    Snare,
    SideStick,
    Clap,
    ClosedHat,
    OpenHat,
    Ride,
    Crash,
    HighTom,
    MiddleTom,
    LowTom,
    Tambourine,
    Cowbell,
}

/// The tracks a kit is split into: the kick, the snare (struck or on its rim), the clap, the hats (closed or open),
/// the ride, the crash, the toms, and each hand percussion.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum DrumTrack {
    Kick,
    Snare,
    Clap,
    Hats,
    Ride,
    Crash,
    Toms,
    Tambourine,
    Cowbell,
}

/// The drum tracks in the order they stand, the kick first, since it holds the kit's sound for the others.
pub const DRUM_TRACKS: [DrumTrack; 9] = [
    DrumTrack::Kick,
    DrumTrack::Snare,
    DrumTrack::Clap,
    DrumTrack::Hats,
    DrumTrack::Ride,
    DrumTrack::Crash,
    DrumTrack::Toms,
    DrumTrack::Tambourine,
    DrumTrack::Cowbell,
];

impl Drum {
    /// The track the piece plays on.
    pub fn track(self) -> DrumTrack {
        match self {
            Drum::Kick => DrumTrack::Kick,
            Drum::Snare | Drum::SideStick => DrumTrack::Snare,
            Drum::Clap => DrumTrack::Clap,
            Drum::ClosedHat | Drum::OpenHat => DrumTrack::Hats,
            Drum::Ride => DrumTrack::Ride,
            Drum::Crash => DrumTrack::Crash,
            Drum::HighTom | Drum::MiddleTom | Drum::LowTom => DrumTrack::Toms,
            Drum::Tambourine => DrumTrack::Tambourine,
            Drum::Cowbell => DrumTrack::Cowbell,
        }
    }
}

/// One bar the drummer plays in a state: the kick's eighths, the backbeat on its piece, the cymbal that keeps time,
/// and any other pieces.
pub struct DrumBar {
    pub kick: Beats,
    pub backbeat: Drum,
    pub backbeat_beats: Beats,
    pub cymbal: Drum,
    pub cymbal_beats: Beats,
    pub others: &'static [(Drum, Beats)],
}

impl DrumBar {
    /// Every piece the bar strikes, each with its eighths.
    pub fn pieces(&self) -> Vec<(Drum, &Beats)> {
        let mut pieces = vec![
            (Drum::Kick, &self.kick),
            (self.backbeat, &self.backbeat_beats),
            (self.cymbal, &self.cymbal_beats),
        ];
        pieces.extend(self.others.iter().map(|(drum, beats)| (*drum, beats)));
        pieces
    }
}

/// A subgenre's drummer.
pub struct DrumStyle {
    pub bars: [DrumBar; STATE_COUNT],
    /// The Energy, 1 to 10, at which the drummer enters each state.
    pub enters: [i64; STATE_COUNT],
}

impl DrumStyle {
    /// The state the drummer plays at an Energy: the lightest below its entry, since the drums keep time throughout.
    pub fn state_at(&self, energy: i64) -> State {
        STATES
            .iter()
            .rev()
            .find(|state| energy >= self.enters[state.index()])
            .copied()
            .unwrap_or(State::Light)
    }

    /// The bar the drummer plays in a state.
    pub fn bar_in(&self, state: State) -> &DrumBar {
        &self.bars[state.index()]
    }
}
