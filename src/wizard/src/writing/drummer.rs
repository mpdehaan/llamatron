// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! The drummer's figures: a drum state's bar split by track, each track striking its own pieces, and the crash that
//! lands a section; the tracks a song's drummer needs; and each drum track's name and instrument, the kick's track
//! holding the kit's sound for the others.

use llamatron_model::objects::instrument::Instrument;
use llamatron_strings::song_wizard::{
    MSG_WIZARD_CLAP_TRACK, MSG_WIZARD_COWBELL_TRACK, MSG_WIZARD_CRASH_TRACK, MSG_WIZARD_HATS_TRACK,
    MSG_WIZARD_KICK_TRACK, MSG_WIZARD_RIDE_TRACK, MSG_WIZARD_SNARE_TRACK,
    MSG_WIZARD_TAMBOURINE_TRACK, MSG_WIZARD_TOMS_TRACK,
};

use crate::drums::{Drum, DrumBar, DrumStyle, DrumTrack, DRUM_TRACKS};
use crate::subgenre::EIGHTHS_IN_A_BAR;
use crate::touch::Beats;
use crate::writing::figure::{Figure, Sound, Stroke};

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
    pub fn instrument(self) -> Instrument {
        match self {
            DrumTrack::Kick => Instrument::general_midi(None),
            _ => Instrument::through_track(DrumTrack::Kick.track_name()),
        }
    }
}

/// The drum tracks a drummer's states strike, with the kick, the crash and the toms always, in the tracks' order.
pub fn tracks_needed(drums: &DrumStyle) -> Vec<DrumTrack> {
    let always = [DrumTrack::Kick, DrumTrack::Crash, DrumTrack::Toms];
    DRUM_TRACKS
        .iter()
        .copied()
        .filter(|track| always.contains(track) || struck_in(drums, *track))
        .collect()
}

/// Whether any of a drummer's bars strikes a piece on a track.
fn struck_in(drums: &DrumStyle, track: DrumTrack) -> bool {
    drums.bars.iter().any(|bar| strikes_on(bar, track))
}

/// Whether a bar strikes a piece on a track.
fn strikes_on(bar: &DrumBar, track: DrumTrack) -> bool {
    bar.pieces()
        .iter()
        .any(|(drum, beats)| drum.track() == track && beats.iter().any(Option::is_some))
}

/// A drum bar's strokes on one track, as a bar of eighths.
pub fn groove_on(bar: &DrumBar, track: DrumTrack) -> Figure {
    let mut figure = Figure::silent(EIGHTHS_IN_A_BAR);
    let pieces = bar.pieces();
    for (drum, beats) in pieces.iter().filter(|(drum, _)| drum.track() == track) {
        strike(&mut figure, *drum, beats);
    }
    figure
}

/// A piece struck on its eighths of a bar.
fn strike(figure: &mut Figure, drum: Drum, beats: &Beats) {
    for (place, touch) in beats.iter().enumerate() {
        if let Some(touch) = touch {
            figure.steps[place] = Some(Stroke::struck(Sound::Drum(drum.piece()), touch.velocity()));
        }
    }
}

/// The crash on a section's first beat.
pub fn crash() -> Figure {
    struck_on_the_one(Drum::Crash, CRASH_HIT)
}

/// The snare struck with the crash and the kick on the song's last hit.
pub fn last_snare() -> Figure {
    struck_on_the_one(Drum::Snare, LAST_SNARE_HIT)
}

/// A drum struck once, on a bar's first beat.
fn struck_on_the_one(drum: Drum, velocity: i64) -> Figure {
    Figure::of_eighths(|place| {
        (place == 0).then_some(Stroke::struck(Sound::Drum(drum.piece()), velocity))
    })
}
