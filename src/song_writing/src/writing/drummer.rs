// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! The drummer's figures: a drum state's bar split by track, each track striking its own pieces, and the crash that
//! lands a section; the tracks a song's drummer needs; and each drum track's name and instrument, the kick's track
//! holding the kit's sound for the others.

use llamatron_core::editing::value_error::ValueError;
use llamatron_model::objects::ids::TrackId;
use llamatron_model::objects::instrument::Instrument;
use llamatron_strings::song_wizard::{
    MSG_WIZARD_CLAP_TRACK, MSG_WIZARD_COWBELL_TRACK, MSG_WIZARD_CRASH_TRACK, MSG_WIZARD_HATS_TRACK,
    MSG_WIZARD_KICK_TRACK, MSG_WIZARD_RIDE_TRACK, MSG_WIZARD_SNARE_TRACK,
    MSG_WIZARD_TAMBOURINE_TRACK, MSG_WIZARD_TOMS_TRACK,
};

use crate::chart::Chart;
use crate::drums::{DrumBar, DrumStyle, DrumTrack, KitPieceKind, DRUM_TRACKS};
use crate::grid::RhythmGrid;
use crate::writing::drum_bars_of;
use crate::writing::figure::{StepFigure, StepSound, Stroke};
use crate::writing::section_drums::SectionBar;

/// How hard the crash lands a section.
const CRASH_HIT: i64 = 112;
/// How hard the snare lands the song's last hit, with the crash and the kick.
const LAST_SNARE_HIT: i64 = 116;

impl DrumTrack {
    pub fn track_name(self) -> &'static str {
        match self {
            DrumTrack::Kick => MSG_WIZARD_KICK_TRACK,
            DrumTrack::Snare => MSG_WIZARD_SNARE_TRACK,
            DrumTrack::Clap => MSG_WIZARD_CLAP_TRACK,
            DrumTrack::Hats => MSG_WIZARD_HATS_TRACK,
            DrumTrack::Ride => MSG_WIZARD_RIDE_TRACK,
            DrumTrack::Crash => MSG_WIZARD_CRASH_TRACK,
            DrumTrack::Toms => MSG_WIZARD_TOMS_TRACK,
            DrumTrack::Tambourine => MSG_WIZARD_TAMBOURINE_TRACK,
            DrumTrack::Cowbell => MSG_WIZARD_COWBELL_TRACK,
        }
    }

    /// The track's instrument: the kit for the kick, every other drum track playing through the kick's.
    pub(crate) fn instrument(self, kick: TrackId) -> Result<Instrument, ValueError> {
        match self {
            DrumTrack::Kick => Instrument::general_midi(None),
            _ => Ok(Instrument::through_track(kick)),
        }
    }
}

/// The drum tracks a song needs, in the tracks' order: those its drummer's states strike, those the shape of one of its
/// sections does, as a solo's climb rides the ride, and the kick, the crash and the toms always.
pub fn tracks_needed(chart: &Chart) -> Vec<DrumTrack> {
    let grid = chart.frame.drummer.grid;
    let bars: Vec<SectionBar> =
        (0..chart.sections.len()).flat_map(|place| drum_bars_of(chart, place, grid)).collect();
    let in_a_section = |track: DrumTrack| bars.iter().any(|bar| !bar.on_track(track).is_silent());
    let by_the_states = tracks_struck(&chart.drummer.style);
    let is_needed = |track: &DrumTrack| by_the_states.contains(track) || in_a_section(*track);
    DRUM_TRACKS.iter().copied().filter(is_needed).collect()
}

/// The drum tracks a drummer's states strike, with the kick, the crash and the toms always, in the tracks' order.
pub(crate) fn tracks_struck(drums: &DrumStyle) -> Vec<DrumTrack> {
    let always = [DrumTrack::Kick, DrumTrack::Crash, DrumTrack::Toms];
    DRUM_TRACKS
        .iter()
        .copied()
        .filter(|track| always.contains(track) || struck_in(drums, *track))
        .collect()
}

/// Whether any of a drummer's bars strikes a piece on a track.
fn struck_in(drums: &DrumStyle, track: DrumTrack) -> bool {
    drums.bars().iter().any(|bar| strikes_on(bar, track))
}

/// Whether a bar strikes a piece on a track.
fn strikes_on(bar: &DrumBar, track: DrumTrack) -> bool {
    bar.pieces()
        .iter()
        .any(|(drum, beats)| drum.track() == track && beats.iter().any(Option::is_some))
}

/// A drum bar's strokes on one track, as a bar on a grid.
pub(crate) fn groove_on(bar: &DrumBar, track: DrumTrack, grid: RhythmGrid) -> StepFigure {
    SectionBar::of(bar, grid).on_track(track)
}

/// The crash on a section's first beat.
pub(crate) fn crash(grid: RhythmGrid) -> StepFigure {
    struck_on_the_one(KitPieceKind::Crash, CRASH_HIT, grid)
}

/// The snare struck with the crash and the kick on the song's last hit.
pub(crate) fn last_snare(grid: RhythmGrid) -> StepFigure {
    struck_on_the_one(KitPieceKind::Snare, LAST_SNARE_HIT, grid)
}

/// A drum struck once, on a bar's first beat.
fn struck_on_the_one(drum: KitPieceKind, velocity: i64, grid: RhythmGrid) -> StepFigure {
    StepFigure::of_steps(grid, |place| {
        (place == 0).then_some(Stroke::struck(StepSound::Drum(drum.piece()), velocity))
    })
}
