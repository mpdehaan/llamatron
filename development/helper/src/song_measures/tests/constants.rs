// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! The words sketched songs are written in, and what each track and chord they name is.

use llamatron_music_theory::numeral::{Numeral, I, II, III, IV, V, VI};
use llamatron_song_writing::band::PlayerRole;
use llamatron_song_writing::drums::DrumTrack;

use crate::song_measures::heard::TrackRole;

/// The words before a song's sections, a section's Energy and chords, a track's sound and lateness, and how loud either
/// is.
pub(super) const HOOK: &str = "hook";
pub(super) const STATES: &str = "states";
pub(super) const LEVEL: &str = "level";
pub(super) const OVER: &str = "over";
pub(super) const SOUND: &str = "sound";
pub(super) const LATE: &str = "late";
pub(super) const LOUD: &str = "loud";
pub(super) const LIMITED: &str = "limited";
/// The style and the player a sketch is of.
pub(super) const STYLE: &str = "sketch";
pub(super) const PLAYER: &str = "guitar";
/// Two players beside it.
pub(super) const BASS: &str = "bass";
pub(super) const ORGAN: &str = "organ";

/// What each track of a sketch is for.
pub(super) const ROLES: &[(&str, TrackRole)] = &[
    ("tune", TrackRole::Tune),
    ("chords", TrackRole::Guide),
    (PLAYER, TrackRole::Player(PlayerRole::Chords)),
    (ORGAN, TrackRole::Player(PlayerRole::Texture)),
    ("lead", TrackRole::Player(PlayerRole::LeadFills)),
    (BASS, TrackRole::Player(PlayerRole::Bass)),
    ("kick", TrackRole::Drum(DrumTrack::Kick)),
    ("snare", TrackRole::Drum(DrumTrack::Snare)),
    ("hats", TrackRole::Drum(DrumTrack::Hats)),
    ("ride", TrackRole::Drum(DrumTrack::Ride)),
    ("crash", TrackRole::Drum(DrumTrack::Crash)),
    ("toms", TrackRole::Drum(DrumTrack::Toms)),
];
/// The chords a section goes over.
pub(super) const CHORDS: &[(&str, Numeral)] = &[
    ("I", I),
    ("II", II),
    ("III", III),
    ("IV", IV),
    ("V", V),
    ("VI", VI),
];
