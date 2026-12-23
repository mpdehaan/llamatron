// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! A subgenre's drummer: a bar for each of four states, quiet to peak, each a different thing to strike (WIZ-26.4),
//! and the Energy at which the drummer enters each. Each piece of the kit plays on a track of its own (SW13).

use llamatron_model::objects::choices::musician::GivingWay;

use crate::band::{Intensity, STATES, STATE_COUNT};
use crate::touch::TouchBar;
use crate::traits::rhythm::{ByLevel, Rhythm};

/// A piece of the kit.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum KitPieceKind {
    Kick,
    Snare,
    SideStick,
    Clap,
    ClosedHat,
    OpenHat,
    PedalHat,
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
pub(crate) const DRUM_TRACKS: [DrumTrack; 9] = [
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

impl KitPieceKind {
    /// The track the piece plays on.
    pub(crate) fn track(self) -> DrumTrack {
        match self {
            KitPieceKind::Kick => DrumTrack::Kick,
            KitPieceKind::Snare | KitPieceKind::SideStick => DrumTrack::Snare,
            KitPieceKind::Clap => DrumTrack::Clap,
            KitPieceKind::ClosedHat | KitPieceKind::OpenHat | KitPieceKind::PedalHat => {
                DrumTrack::Hats
            }
            KitPieceKind::Ride => DrumTrack::Ride,
            KitPieceKind::Crash => DrumTrack::Crash,
            KitPieceKind::HighTom | KitPieceKind::MiddleTom | KitPieceKind::LowTom => {
                DrumTrack::Toms
            }
            KitPieceKind::Tambourine => DrumTrack::Tambourine,
            KitPieceKind::Cowbell => DrumTrack::Cowbell,
        }
    }
}

/// One piece of the kit's bar in a rhythm, and the strokes the drummer adds to it every second bar of a section, for a
/// figure two bars long.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) struct DrumPart {
    pub(crate) piece: KitPieceKind,
    pub(crate) bar: TouchBar,
    pub(crate) added: Option<TouchBar>,
}

/// One bar the drummer plays in a state: the kick's eighths, the backbeat on its piece, the cymbal that keeps time,
/// any other pieces, and the pieces the drummer adds to every second bar.
#[derive(Clone)]
pub struct DrumBar {
    pub kick: TouchBar,
    pub(crate) backbeat: KitPieceKind,
    pub backbeat_beats: TouchBar,
    pub(crate) cymbal: KitPieceKind,
    pub cymbal_beats: TouchBar,
    pub(crate) others: &'static [(KitPieceKind, TouchBar)],
    pub added: Vec<(KitPieceKind, TouchBar)>,
}

impl DrumBar {
    /// Every piece the bar strikes, each with its eighths.
    pub fn pieces(&self) -> Vec<(KitPieceKind, TouchBar)> {
        let mut pieces = vec![
            (KitPieceKind::Kick, self.kick),
            (self.backbeat, self.backbeat_beats),
            (self.cymbal, self.cymbal_beats),
        ];
        pieces.extend(self.others.iter().copied());
        pieces
    }
}

/// A subgenre's drummer: the rhythm of each part of the kit in each state, quiet to peak.
#[derive(Clone)]
pub struct DrumStyle {
    pub(crate) kick: ByLevel<&'static Rhythm>,
    pub(crate) snare: ByLevel<&'static Rhythm>,
    pub(crate) cymbals: ByLevel<&'static Rhythm>,
    pub(crate) percussion: ByLevel<&'static Rhythm>,
    /// The Energy, 1 to 10, at which the drummer enters each state.
    pub enters: [i64; STATE_COUNT],
    /// How the drummer's Musician gives way to the tune.
    pub gives_way: GivingWay,
    pub(crate) feel: &'static Rhythm,
    pub(crate) fills: &'static Rhythm,
}

/// How a drummer fills, after the drumming styles: down the kit on every step of the grid; funk's one beat of snare
/// sixteenths at most; the dance floor's kick never stopping; the sixties' tambourine playing on through the fill; or a
/// ballad's beat of silence taking the place of every other beat's fill.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub(crate) enum FillStyle {
    #[default]
    DownTheKit,
    OneBeatSnare,
    WithSteadyKick,
    WithSteadyTambourine,
    OneBeatRest,
}

/// Where a drummer sits against the beat (WIZ-26.20).
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub(crate) enum DrumFeel {
    #[default]
    OnTheBeat,
    /// Behind the beat, the snare and the cymbals furthest, the kick least.
    LaidBack,
    /// Ahead of the beat, every piece by about the same.
    Pushed,
    /// The snare a little behind the beat, the kick and the cymbals on it: soul's lean.
    SnareBehind,
}

/// How far each piece of a laid-back and of a pushed drummer moves, in milliseconds, late above zero: Danielsen and
/// others 2015 and Camara and others 2020, a drummer at 96 beats a minute, the offset roughly the same at any tempo.
/// The pushed offsets are measured against the same drummers' own on-the-beat playing, which ran 9 to 14 ms early.
const LAID_BACK_KICK: f64 = 7.0;
const LAID_BACK_SNARE: f64 = 17.0;
const LAID_BACK_CYMBALS: f64 = 15.0;
const PUSHED_KICK: f64 = -39.0;
const PUSHED_SNARE: f64 = -38.0;
const PUSHED_CYMBALS: f64 = -37.0;
/// How far soul's snare sits behind the beat: about 10 ms, mostly on beat 2, on two of seven records measured (Carter
/// and von Appen 2024-25); the kick and the cymbals on the beat.
const SOUL_SNARE: f64 = 10.0;
const ON_THE_BEAT: f64 = 0.0;

impl DrumFeel {
    /// How far a drum track moves against the beat, in milliseconds, late above zero: the snare and the clap as the
    /// snare, the cymbals, the toms and the hand percussion as the cymbals.
    pub(crate) fn offset_of(self, track: DrumTrack) -> f64 {
        let (kick, snare, cymbals) = match self {
            DrumFeel::OnTheBeat => return ON_THE_BEAT,
            DrumFeel::LaidBack => (LAID_BACK_KICK, LAID_BACK_SNARE, LAID_BACK_CYMBALS),
            DrumFeel::Pushed => (PUSHED_KICK, PUSHED_SNARE, PUSHED_CYMBALS),
            DrumFeel::SnareBehind => (ON_THE_BEAT, SOUL_SNARE, ON_THE_BEAT),
        };
        match track {
            DrumTrack::Kick => kick,
            DrumTrack::Snare | DrumTrack::Clap => snare,
            DrumTrack::Hats
            | DrumTrack::Ride
            | DrumTrack::Crash
            | DrumTrack::Toms
            | DrumTrack::Tambourine
            | DrumTrack::Cowbell => cymbals,
        }
    }
}

impl DrumStyle {
    /// The state the drummer plays at an Energy: the quietest below its entry, since the drums keep time throughout.
    pub(crate) fn state_at(&self, energy: i64) -> Intensity {
        STATES
            .iter()
            .rev()
            .find(|state| energy >= self.enters[state.index()])
            .copied()
            .unwrap_or(Intensity::Quiet)
    }

    /// The bar the drummer plays in a state: the state's rhythm of each part of the kit.
    pub fn bar_in(&self, state: Intensity) -> DrumBar {
        let level = state.index();
        let kick = self.kick[level].drum_part();
        let snare = self.snare[level].drum_part();
        let cymbal = self.cymbals[level].drum_part();
        let added = |part: &DrumPart| Some((part.piece, part.added?));
        DrumBar {
            kick: kick.bar,
            backbeat: snare.piece,
            backbeat_beats: snare.bar,
            cymbal: cymbal.piece,
            cymbal_beats: cymbal.bar,
            others: self.percussion[level].pieces(),
            added: [kick, snare, cymbal].iter().filter_map(added).collect(),
        }
    }

    /// The bar the drummer plays in each state, quiet to peak.
    pub fn bars(&self) -> [DrumBar; STATE_COUNT] {
        STATES.map(|state| self.bar_in(state))
    }

    /// Where the drummer sits against the beat.
    pub(crate) fn drum_feel(&self) -> DrumFeel {
        self.feel.feel()
    }

    /// How the drummer fills.
    pub(crate) fn fill_style(&self) -> FillStyle {
        self.fills.fill_style()
    }
}
